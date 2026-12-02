#!/usr/bin/env bash
# ==============================================================================
# Immich PostgreSQL Database Weekly Maintenance & Optimizer
# ==============================================================================
set -euo pipefail

LOG_FILE="/var/log/immich-db-maintenance.log"
DATE=$(date '+%Y-%m-%d %H:%M:%S')

echo "[$DATE] Starting Immich PostgreSQL VACUUM ANALYZE..." >> "$LOG_FILE"
if docker exec -i immich-postgres psql -U postgres -d immich -c "VACUUM ANALYZE;" >> "$LOG_FILE" 2>&1; then
    echo "[$DATE] SUCESSO: Otimização do banco de dados do Immich concluída!" >> "$LOG_FILE"
else
    echo "[$DATE] ERRO: Falha na otimização do banco do Immich!" >> "$LOG_FILE"
    exit 1
fi
