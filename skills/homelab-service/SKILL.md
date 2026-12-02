---
name: homelab-service
description: Add, update or remove a Docker service in Matheus's homelab following the house pattern (stack folder, Tailscale-only ports, .env secrets, monitoring probe, logs, repo + changelog). Use when the user asks to install/host/run any app or service on lefish or home (e.g. Vaultwarden, n8n, Gitea, an API).
---

# Add a homelab service

## 1. Decide the host
* **lefish**: heavy, needs disk/CPU/RAM, or data on the HDD (`/mnt/storage`).
* **home** (Pi): tiny and always-on (DNS, small APIs). arm64 images only; avoid heavy writes to the microSD.

## 2. Create the stack
`~/stacks/<service>/compose.yaml` on the host:
* Pin image versions (no `latest`); prefer releases at least two weeks old.
* Publish ports ONLY on the host's Tailscale IP and/or 127.0.0.1: `"100.103.182.63:PORT:PORT"`. Never `0.0.0.0`.
  (The host firewall drops LAN traffic anyway; this keeps it defense-in-depth.)
* Secrets in `~/stacks/<service>/.env` (chmod 600); commit only `.env.example`.
* `restart: unless-stopped`; data in a bind mount (`./data` or `/mnt/storage/<service>` on lefish).
* Check `docker compose config -q`, then `docker compose up -d`, then `docker compose ps` / logs.

## 3. Observe it
* Add a blackbox probe in `hosts/home/monitoring/prometheus.yml` (`blackbox_http`, labels `service` and `slo`),
  copy to `home:~/stacks/monitoring/`, then `curl -XPOST http://127.0.0.1:9090/-/reload` on home.
* Logs are collected automatically by Alloy → Loki (label `container`).
* Verify: probe_success = 1 in Prometheus; the service appears in Grafana "Homelab · SLOs e saúde".

## 4. Public exposure (only if the user wants it on the internet)
Through Cloudflare Tunnel with its own hostname and the 404 catch-all. Never open router ports.

## 5. Record it
Repo `hosts/<host>/<service>/compose.yaml` + `.env.example`, a CHANGELOG line, PLAYBOOK inventory row (URL),
and a runbook if it has its own failure modes. Follow `homelab-ops` safety rules.
