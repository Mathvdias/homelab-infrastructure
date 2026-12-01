#!/usr/bin/env bash
# ==============================================================================
# Homelab Health & SRE Observability Monitor (Healthchecks.io)
# Host: lefish (Dell OptiPlex 7050 Micro) — HD do Immich + Immich. Desde 2026-12-01.
# O endereço de ping fica em /etc/homelab-health.conf (HC_URL=...). Sem ele, só registra no log.
# ==============================================================================
set -u
HC_URL=$(grep -oP "^HC_URL=\"?\K[^\" ]*" /etc/homelab-health.conf 2>/dev/null | head -1)  # só lê o link, não executa o arquivo
LOG_FILE="/var/log/homelab-health.log"
DATE_STR=$(date '+%Y-%m-%d %H:%M:%S')
HD_UUID="f06c3220-c00b-4487-90a0-5712579bf403"
ERRORS=0
WARNINGS=()
log() { echo "[$DATE_STR] $1" >> "$LOG_FILE"; }
hc() { [ -n "$HC_URL" ] && curl -fsS -m 10 --retry 3 "$@" >/dev/null 2>&1; return 0; }

hc "${HC_URL}/start"

# 1. HD montado
if ! mountpoint -q /mnt/storage; then
    ERRORS=$((ERRORS + 1)); WARNINGS+=("CRITICO: HD do Immich (/mnt/storage) NAO esta montado!")
fi

# 2. Backup diário do banco do Immich (feito pelo próprio Immich em /mnt/storage/immich/backups)
LATEST_BACKUP=$(find /mnt/storage/immich/backups/ -name "*.sql.gz" -mtime -2 -type f 2>/dev/null | sort | tail -n 1)
if [ -z "$LATEST_BACKUP" ]; then
    ERRORS=$((ERRORS + 1)); WARNINGS+=("CRITICO: Nenhum dump do banco do Immich nas ultimas 48 horas!")
else
    BACKUP_SIZE_MB=$(du -m "$LATEST_BACKUP" | cut -f1)
    if [ "$BACKUP_SIZE_MB" -lt 10 ]; then
        ERRORS=$((ERRORS + 1)); WARNINGS+=("CRITICO: O dump do Immich ($LATEST_BACKUP) tem apenas ${BACKUP_SIZE_MB}MB!")
    else
        log "OK: Backup Immich validado ($LATEST_BACKUP - ${BACKUP_SIZE_MB}MB)"
    fi
fi

# 3. SMART do HD WD (achado pelo UUID, não depende de ser sda/sdb)
DISK="/dev/$(lsblk -no PKNAME /dev/disk/by-uuid/$HD_UUID 2>/dev/null)"
SMART_STATUS=$(smartctl -H "$DISK" 2>/dev/null | grep "self-assessment test result" | awk '{print $NF}')
if [ "$SMART_STATUS" != "PASSED" ]; then
    ERRORS=$((ERRORS + 1)); WARNINGS+=("EMERGENCIA: HD WD ($DISK) FALHOU no SMART! Status: ${SMART_STATUS:-sem leitura}")
else
    REALLOCATED=$(smartctl -A "$DISK" 2>/dev/null | awk '$1=="5" {print $10}')
    PENDING=$(smartctl -A "$DISK" 2>/dev/null | awk '$1=="197" {print $10}')
    if [ "${REALLOCATED:-0}" -gt 0 ] || [ "${PENDING:-0}" -gt 0 ]; then
        ERRORS=$((ERRORS + 1)); WARNINGS+=("ALERTA HD: setores remapeados ($REALLOCATED) ou pendentes ($PENDING)!")
    else
        log "OK: SMART $DISK PASSED (0 setores ruins)"
    fi
fi

# 4. Temperatura da CPU
TZONE=$(grep -l x86_pkg_temp /sys/class/thermal/thermal_zone*/type 2>/dev/null | head -1)
TEMP_C=$(( $(cat "${TZONE%/type}/temp" 2>/dev/null || echo 0) / 1000 ))
if [ "$TEMP_C" -gt 85 ]; then WARNINGS+=("AVISO TERMICO: CPU do lefish a ${TEMP_C}C!"); fi

# 5. Espaço em disco (SSD e HD)
SSD_USE=$(df / | tail -n 1 | awk '{print $5}' | sed 's/%//')
HD_USE=$(df /mnt/storage 2>/dev/null | tail -n 1 | awk '{print $5}' | sed 's/%//')
[ "$SSD_USE" -gt 85 ] && { ERRORS=$((ERRORS + 1)); WARNINGS+=("ALERTA ESPACO: SSD em ${SSD_USE}%!"); }
[ "${HD_USE:-0}" -gt 90 ] && { ERRORS=$((ERRORS + 1)); WARNINGS+=("ALERTA ESPACO: HD em ${HD_USE}%!"); }

# 6. Containers do Immich
for c in immich-server immich-postgres immich-redis immich-machine-learning; do
    STATE=$(docker inspect -f '{{.State.Status}}' "$c" 2>/dev/null || echo "ausente")
    [ "$STATE" != "running" ] && { ERRORS=$((ERRORS + 1)); WARNINGS+=("CONTAINER: $c esta $STATE"); }
done

# 7. Conclusão
if [ $ERRORS -gt 0 ]; then
    ALERT_MSG="FALHA NO HOMELAB (lefish):\n"
    for w in "${WARNINGS[@]}"; do ALERT_MSG="${ALERT_MSG}\n- ${w}"; log " -> $w"; done
    hc --data-raw "$(echo -e "$ALERT_MSG")" "${HC_URL}/fail"
    echo "FALHA: $(echo -e "$ALERT_MSG" | tail -n +2)" >&2
    exit 1
else
    STATUS_SUMMARY="HOMELAB (lefish) SAUDAVEL: Backup Immich OK (${BACKUP_SIZE_MB:-0}MB) | SMART PASSED | CPU: ${TEMP_C}C | SSD: ${SSD_USE}% | HD: ${HD_USE}%"
    log "SUCESSO: $STATUS_SUMMARY"
    hc --data-raw "$STATUS_SUMMARY" "${HC_URL}"
    echo "OK: $STATUS_SUMMARY"
    exit 0
fi
