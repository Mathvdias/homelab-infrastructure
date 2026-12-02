# 🛸 Homelab Infrastructure (Infrastructure as Code)

> **"In SRE culture, we treat servers as Cattle, not Pets."**

Real, deployed configuration of Matheus Dias's homelab: compose stacks, host configs, health checks and
maintenance jobs for every node. **What is in `hosts/` is what runs.** Secrets are never committed
(`.env`, tunnel tokens and Healthchecks.io ping URLs live only on the hosts; see the `*.example` files).

---

## 🗺️ Topology (since 2026-12-01)

```text
Starlink Gen 3 ── bypass mode (modem + dish power only, no routing/Wi-Fi)
      │
Huawei WiFi BE3 ── router, LAN 10.10.0.0/24, firewall on, UPnP off
      ├── household Wi-Fi
      ├── guest Wi-Fi: Tuya cameras + visitors (internet only, isolated from the LAN)
      ├── lefish  (Dell OptiPlex 7050 Micro) ─ 10.10.0.111 · Tailscale 100.103.182.63
      └── home    (Raspberry Pi 4)           ─ 10.10.0.109 · Tailscale 100.92.173.88

Remote access: Tailscale (WireGuard mesh, MagicDNS). Public services: Cloudflare Tunnel (zero open ports).
Services bind only to the Tailscale IP and/or 127.0.0.1 — nothing is published on the LAN.
```

## 🖥️ Hosts

| Host | Hardware | OS | Role | Services |
| :--- | :--- | :--- | :--- | :--- |
| **lefish** | Dell OptiPlex 7050 Micro · i5-7500T (Quick Sync) · 16 GB · 128 GB M.2 SATA SSD + 1 TB 2.5" HDD (internal bay) | Debian 13, headless | Primary workhorse | Immich (server, ML via OpenVINO, Postgres, Redis), Loki (logs), ntfy (alerts), exporters |
| **home** | Raspberry Pi 4 · 4 GB · 32 GB microSD | Raspberry Pi OS (Debian 13) | Watcher / DNS / small services | Prometheus, Alertmanager, blackbox, Grafana, Pi-hole (tailnet DNS), Tailscale (kernel mode), `tesouro-backend-go` + cloudflared + watchtower, tesouro cron jobs |

## 💾 Storage

| Where | What |
| :--- | :--- |
| lefish SSD | OS, Docker, Immich Postgres (`/srv/immich/pgdata`) |
| lefish HDD `/mnt/storage` (by UUID, `nofail`) | Immich library, thumbnails, encoded video, nightly DB dumps (`immich/backups`) |
| home microSD | OS, Docker (`/var/lib/docker`, `/var/lib/containerd`), Pi-hole config (`~/stacks/pihole`) |

> ⚠️ The photo library still has a **single copy** on a 6-year-old HDD (SMART healthy). An offsite/second backup is pending.

## 🔭 Observability

```text
home (Pi, the watcher)                         lefish (the heavy lifter)
  Prometheus ── scrapes ──► node / cAdvisor / smartctl / postgres exporters
  blackbox ─── probes ───► Immich · tesouro API · Pi-hole DNS · Grafana
  Alertmanager ──► ntfy (topic homelab-alertas, over Tailscale)   Loki ◄── Alloy (logs of both hosts)
       └── Watchdog every minute ──► Healthchecks.io (dead man's switch: silence = e-mail)
  Grafana http://100.92.173.88:3000 — "Homelab · SLOs e saúde", Node Exporter Full, cAdvisor
```

* SLOs and burn-rate alerts: `hosts/home/monitoring/rules/slo.yml` (targets in `docs/REQUIREMENTS.md`).
* Infra alerts: target down, disk < 15 %, SMART failing, Immich backup > 26 h, temperature, crash loops.
* The Pi writes only metrics (15 d); logs go to lefish's SSD (30 d) to spare the microSD.

## 🔐 Access

* SSH key-only, no root/password. Day-to-day: `ssh lefish` / `ssh home` with a **Google Titan** security key
  (`ecdsa-sk`, touch required; Homebrew OpenSSH). Older keys stay authorized as break-glass fallback.
* Everything administrative listens only on the Tailscale IP or 127.0.0.1.

## 📁 Repository structure

```text
homelab-infrastructure/
├── hosts/
│   ├── lefish/
│   │   ├── immich/compose.yaml, .env.example
│   │   ├── etc/docker/daemon.json
│   │   ├── etc/sysctl.d/99-homelab.conf
│   │   ├── etc/homelab-health.conf.example
│   │   ├── bin/homelab-health-check.sh, bin/immich-db-maintenance.sh
│   │   ├── monitoring/          # exporters, Loki, Alloy, ntfy
│   │   └── crontab.root
│   └── home/
│       ├── pihole/compose.yaml
│       ├── tailscale/compose.yaml
│       ├── tesouro-backend-go/docker-compose.yml, .env.example
│       ├── etc/docker/daemon.json
│       ├── etc/homelab-health.conf.example
│       ├── bin/homelab-health-check.sh
│       ├── monitoring/          # Prometheus, rules, Alertmanager, blackbox, Grafana
│       └── crontab.root, crontab.matheus
├── scripts/setup-kernel-tuning.sh      # BBR, swappiness, ip_nonlocal_bind (sysctl.d, idempotent)
├── docs/                              # REQUIREMENTS, PLAYBOOK, postmortems/
└── configs/prometheus/prometheus.yml   # superseded by hosts/home/monitoring
```

## 🩺 Operations

* **Health checks** — every host runs `bin/homelab-health-check.sh` at 22:30 (root cron) and pings its own
  Healthchecks.io check. The ping URL is read (never sourced) from `/etc/homelab-health.conf`.
  * `lefish`: HDD mounted, Immich DB dump < 48 h, SMART, CPU temperature, SSD/HDD usage, Immich containers.
  * `home`: CPU throttling/temperature, microSD usage, core containers.
* **Immich database** — nightly dump by Immich itself (02:00, keeps 14) + weekly `VACUUM ANALYZE` (Sunday 03:00).
* **Updates** — `unattended-upgrades` on lefish; watchtower updates the tesouro containers on home.
* **Access** — SSH is key-only (no root, no passwords); remote access only through Tailscale.

## ⚡ Rebuilding `lefish` from scratch

```bash
# Debian 13 minimal (no desktop), user `matheus`, SSH key-only. Then:
sudo bash scripts/setup-kernel-tuning.sh
# Docker CE + compose plugin and Tailscale from their official apt repositories, then:
sudo install -m 644 hosts/lefish/etc/docker/daemon.json /etc/docker/daemon.json && sudo systemctl restart docker
echo 'UUID=<hdd-uuid> /mnt/storage ext4 defaults,noatime,nofail 0 2' | sudo tee -a /etc/fstab && sudo mount /mnt/storage
mkdir -p ~/stacks && cp -r hosts/lefish/immich ~/stacks/ && cp ~/stacks/immich/.env.example ~/stacks/immich/.env   # set real passwords
# Restore Postgres from the newest dump in /mnt/storage/immich/backups (Immich "restore" docs), then:
(cd ~/stacks/immich && docker compose up -d)
sudo install -m 755 hosts/lefish/bin/*.sh /usr/local/bin/ && sudo crontab hosts/lefish/crontab.root
sudo install -m 644 hosts/lefish/etc/homelab-health.conf.example /etc/homelab-health.conf   # paste the real ping URL
```

## 📜 Changelog

* **2026-12-01** — Network rebuilt: Starlink in bypass mode → Huawei BE3; TP-Link retired, cameras on the guest
  network. The OptiPlex was reinstalled headless over the network as `lefish` (Debian 13, preseed, no USB/monitor).
  Immich and its 1 TB HDD moved from the Pi to lefish (Postgres on SSD, ML via OpenVINO, Quick Sync available).
  The Pi no longer depends on the HDD (Docker data-root and Pi-hole config back on the microSD).
  Later the same day: Titan hardware-key SSH, Tailscale on the Pi switched to kernel mode, full observability
  stack (Prometheus/Alertmanager/Grafana on the Pi, Loki/ntfy/exporters on lefish), SLOs, postmortems.
