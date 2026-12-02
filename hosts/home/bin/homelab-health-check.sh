#!/usr/bin/env bash
# ==============================================================================
# Homelab Health & SRE Observability Monitor with Healthchecks.io Ping
# Host: home (Raspberry Pi 4 - Manaus)
# 2026-12-01: o HD e o Immich foram para o lefish; as checagens deles saíram daqui.
# ==============================================================================
set -u
HC_URL=$(grep -oP "^HC_URL=\"?\K[^\" ]*" /etc/homelab-health.conf 2>/dev/null | head -1)  # só lê o link, não executa o arquivo
LOG_FILE="/var/log/homelab-health.log"
DATE_STR=$(date '+%Y-%m-%d %H:%M:%S')
ERRORS=0
WARNINGS=()
log() { echo "[$DATE_STR] $1" >> "$LOG_FILE"; }

curl -fsS -m 10 --retry 3 "${HC_URL}/start" >/dev/null 2>&1 || true

# 1. Throttling térmico / subtensão da CPU
THROTTLED=$(vcgencmd get_throttled 2>/dev/null | cut -d= -f2)
TEMP=$(vcgencmd measure_temp 2>/dev/null | cut -d= -f2)
if [ "$THROTTLED" != "0x0" ]; then
    log "AVISO: Throttling registrado na CPU: $THROTTLED (Temp atual: $TEMP)"
    if [[ "$THROTTLED" =~ 0x[0-9a-f]*[28][0-9a-f]* ]]; then
        WARNINGS+=("AVISO TERMICO: Raspberry Pi sob thermal throttling ativo agora ($TEMP, code: $THROTTLED)!")
    fi
else
    log "OK: CPU sem throttling (Temp: $TEMP)"
fi

# 2. Espaço no cartão MicroSD
SD_USE=$(df / | tail -n 1 | awk '{print $5}' | sed 's/%//')
if [ "$SD_USE" -gt 85 ]; then
    ERRORS=$((ERRORS + 1))
    WARNINGS+=("ALERTA ESPACO: Cartao MicroSD em ${SD_USE}% de uso!")
fi

# 3. Containers essenciais do Pi
for c in pihole tailscale tesouro-backend-go-cloudflared-1 tesouro-backend-go-liturgical-backend-1; do
    STATE=$(docker inspect -f '{{.State.Status}}' "$c" 2>/dev/null || echo "ausente")
    if [ "$STATE" != "running" ]; then
        ERRORS=$((ERRORS + 1))
        WARNINGS+=("CONTAINER: $c esta $STATE")
    fi
done

# 4. Conclusão e Envio de Notificação (Healthchecks.io)
if [ $ERRORS -gt 0 ]; then
    ALERT_MSG="FALHA NO HOMELAB (Pi):\n"
    for w in "${WARNINGS[@]}"; do
        ALERT_MSG="${ALERT_MSG}\n- ${w}"
        log " -> $w"
    done
    curl -fsS -m 10 --retry 3 --data-raw -e "$ALERT_MSG" "${HC_URL}/fail" >/dev/null 2>&1 || true
    echo "FALHA: Notificacao enviada ao Healthchecks.io" >&2
    exit 1
else
    STATUS_SUMMARY="HOMELAB (Pi) SAUDAVEL: Temp: ${TEMP} | MicroSD: ${SD_USE}% | containers OK"
    log "SUCESSO: $STATUS_SUMMARY"
    curl -fsS -m 10 --retry 3 --data-raw "$STATUS_SUMMARY" "${HC_URL}" >/dev/null 2>&1 || true
    echo "OK: Sucesso! Ping enviado com sucesso para Healthchecks.io."
    exit 0
fi
