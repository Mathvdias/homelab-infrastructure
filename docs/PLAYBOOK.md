# Homelab — Operations Playbook

## 0. Inventory

| Host | LAN | Tailscale | Role |
| :--- | :--- | :--- | :--- |
| `lefish` (Dell OptiPlex 7050 Micro) | 10.10.0.111 | 100.103.182.63 | Immich, observability |
| `home` (Raspberry Pi 4) | 10.10.0.109 | 100.92.173.88 | Pi-hole, Tailscale, tesouro API |
| Huawei BE3 | 10.10.0.1 | — | router, Wi-Fi, guest network |

## 1. Post-change checklist (run after ANY change)
1. `ssh` to both hosts over Tailscale; `docker ps` — all containers `Up`/`healthy`.
2. Immich: `curl http://100.103.182.63:2283/api/server/ping` → `pong`.
3. DNS: `dig @100.92.173.88 debian.org` → an answer, three times.
4. Tesouro: `curl -s -o /dev/null -w '%{http_code}' https://api.salvemaria.xyz/health` → `200`.
5. `lefish`: `mountpoint /mnt/storage`; link speed `cat /sys/class/net/enp0s31f6/speed` → `1000`.
6. Grafana: no firing alerts; SLO panel green.

## 2. Safe shutdown / power work
1. `home`: `sudo systemctl poweroff` (no power button). Wait for the green LED to stop.
2. `lefish`: short press on the power button (graceful) or `sudo systemctl poweroff`.
3. Then BE3 and Starlink. Power on: Starlink → BE3 → servers (any order). Run the checklist.

## 3. Runbooks

### DNS over Tailscale fails, SSH works
Tailscale on `home` must be in kernel mode (`TS_USERSPACE=false`, `tailscale0` exists). `ip -br a | grep tailscale0`;
if missing: `cd ~/stacks/tailscale && docker compose up -d`. Then `cd ~/stacks/pihole && docker compose up -d --force-recreate`.

### Immich down
`ssh matheus@100.103.182.63`; `mountpoint /mnt/storage` (HDD missing → check SMART, cable, `sudo mount -a`);
`cd ~/stacks/immich && docker compose ps && docker compose logs --tail 100 immich-server`; `docker compose up -d`.

### Restore the Immich database
```bash
cd ~/stacks/immich && docker compose stop immich-server immich-machine-learning
gunzip --stdout /mnt/storage/immich/backups/<newest>.sql.gz \
  | sed "s/SELECT pg_catalog.set_config('search_path', '', false);/SELECT pg_catalog.set_config('search_path', 'public, pg_catalog', true);/g" \
  | docker exec -i immich-postgres psql --dbname=postgres --username=postgres
docker compose up -d
```
Verify counts: `select count(*) from asset;` matches the last known value.

### HDD health alert (SMART)
Stop writes if reallocated/pending sectors grow. Confirm the latest restic snapshot, order a replacement disk,
restore to it (DATA-2 RTO ≤ 4 h).

### Migrating data between paths/hosts
Before writing: `readlink -f <path>` and `df <path>` for **every** source and destination. Never `cmd src > dst`
when `dst` may alias `src`. Snapshot the list of running containers first; verify counts after.

## 4. Incident response
1. Declare: write the start time and symptom. One person drives.
2. Mitigate first (restore service), root-cause second.
3. Communicate status in one place.
4. Within 48 h: blameless postmortem in `docs/postmortems/` with timeline, root cause and action items.
