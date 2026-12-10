# Changelog

All notable changes to the homelab. Format: [Keep a Changelog](https://keepachangelog.com/). Incidents link to
their postmortems in `docs/postmortems/`.

## [Unreleased]

### Security
- `lefish`: nftables `forward` chain (priority -1) drops new LAN (`enp0s31f6`) connections to `docker0`/`br-*`. Docker-published ports bypass the `input` chain via DNAT, so a dev `-p 5432:5432` was reachable from the whole LAN; now containers are Tailscale-only. Verified from Mac and Pi over LAN (blocked) and Tailscale (open). Tried `"ip"` in `daemon.json` first: Docker 29.1 ignores it (bridge kept `host_binding_ipv4=0.0.0.0`), reverted.
- `home`: Pi-hole upstream now goes through a new `unbound` container (klutchell/unbound 1.26.3, pinned digest) that forwards to Quad9 dns11 over DNS-over-TLS. Packet capture before: every queried domain left the house in clear text to Starlink; after: only TCP 853. ECS kept (CDN latency). `tcpdump` installed on `home` for these checks.
- `lefish`: Loki `analytics.reporting_enabled: false` — it was phoning home to stats.grafana.org (Grafana, both Alloys already had reporting off).

### Changed
- `home`: Pi-hole upstreams → Quad9 ECS (9.9.9.11, 149.112.112.11), dropped Cloudflare 1.1.1.2/1.0.0.2 — non-ECS resolvers sent Instagram/Facebook CDN to distant nodes (57–137 ms vs ~36 ms). Starlink link audited the same day: bypass mode, no power save, no alerts.

### Added
- `lefish`: remote Docker for the Mac (hybrid dev). Mac context `lefish` → `ssh://lefish-dev` (agent key, ControlMaster), Colima stopped and kept only as offline fallback. Mac shell guard refuses `prune`/`volume rm` on this context because Immich shares the daemon.
- `home`: "Clima da casa" — mqtt2prometheus v0.1.7 (host network, 127.0.0.1:9641) exposes the existing BME280 + Xiaomi
  (Theengs BLE) MQTT readings; Prometheus job `clima`, alerts ServidoresQuente (>35 °C 15m) / SensorBateriaBaixa / SensorSemDados,
  Grafana dashboard "Clima da casa".
- `home`: **painel** (apps/painel) at http://100.92.173.88/ — own SSR start page in Rust (Axum 0.8 + Askama 0.14), `scratch`
  image 3.7 MB, ~1 MB RAM, ~2 ms per page; reads Prometheus/Alertmanager on 127.0.0.1 (host network) to show alerts,
  link checks, climate sensors, Pi-hole and host stats. Replaced Homepage v2.8.0 (374 MB image, 110 MB RAM; stack stopped,
  ~/stacks/homepage kept on host for rollback). Blackbox probe `painel`.
- Pi-hole 2026-12-08: removed YouTube Restricted Mode from SafeSearch (it hides all comments and the API override
  made YouTube apps hang); Google/Bing/DDG SafeSearch unchanged.
- Pi-hole 2026-12-07: SafeSearch for everyone (Google/YouTube moderate/Bing/DDG, A+AAAA), Hagezi DoH blocklist,
  query DB 30 days / write every 5 min, pihole-exporter v1.4.0 (app password, 127.0.0.1:9617) + Prometheus job +
  alerts PiholeBlockingDisabled / PiholeBlocklistsTooSmall / PiholeNoQueries + Grafana dashboard "Pi-hole · DNS da casa".
  Settings documented in hosts/home/pihole/SETTINGS.md.
- Pi-hole cleanup (2026-12-06): removed 12 stale `zangadoprojets` lists + `slyfox1186` regex list (they blocked apple.com,
  WhatsApp, Instagram, Google Safe Browsing, Akamai). Lists now: OISD big, StevenBlack, OISD NSFW, Hagezi TIF medium,
  StevenBlack gambling, BlocklistProject gambling (3.87M -> 1.24M unique). Regex "Cassino" narrowed to whole words
  (no more `bet*`/`bingo*`), added `(^|\.)bet\.br$`. Upstreams Quad9 + Cloudflare malware-blocking (1.1.1.2), DNSSEC on.
  Image 2025.11.1 -> 2026.11.0 (Core 6.6 / FTL 6.9). Backup on home: ~/backups/pihole-20261206.
- Alloy `--disable-reporting` on both hosts (its usage stats to stats.grafana.org were 74% of all DNS queries).
- Pi-hole on `home` now also listens on the LAN (`10.10.0.109:53` tcp/udp) so the BE3 can hand it out as the household DNS
- BE3: DHCP static binding `home` → 10.10.0.109 and DHCP DNS = 10.10.0.109 (alternate 10.10.0.1 as fallback).
- BE3 2026-12-07: alternate DNS removed (Android was using 10.10.0.1 and bypassing Pi-hole) and IPv6 turned OFF
  (BE3 advertised its own IPv6 DNS via RA with no option to change it). Tailscale still direct over IPv4 (MappingVariesByDestIP=false).
  Trade-off: if `home` is down, the LAN has no DNS -> re-add 10.10.0.1 in BE3 LAN page as break-glass.
  (Docker DNAT bypasses the nftables input chain; port bound to the LAN IP only, no IPv6 exposure).
- Host firewalls (nftables `table inet homelab`, systemd `homelab-firewall.service`) on `lefish` and `home`:
  default-drop input; allowed: Tailscale, Docker bridges, ICMP, DHCP, Tailscale UDP 41641, and SSH from the
  LAN only for the Mac's MAC (break-glass). Other LAN devices can no longer reach SSH or mDNS on the servers.

- **Incus 7.7** (Zabbly repo, key 4EFC…DCFD verified) on `lefish` for VMs and system containers: btrfs pool
  (60 GiB), bridge `incusbr0` 10.20.0.0/24 with NAT, web UI on `100.103.182.63:8443` (Tailscale only), Docker
  FORWARD exception (`incus-docker-forward.service`), firewall allows `incusbr0`. First VM: `k3s-lab` (Debian 13, 2 vCPU, 4 GiB).
- k3s v1.37.2 lab in VM `k3s-lab` (binary SHA-256 verified, installer reviewed), API on `100.103.182.63:6443` via
  Incus NAT proxy; kubeconfig `~/.kube/k3s-lab.yaml` on the Mac.
- Skills `homelab-ops`, `homelab-service`, `homelab-vm` (Claude Code + agy) and `docs/GUIDE.md`.

### Removed
- VMs `k3s-lab` and `sandbox` deleted at the user's request after testing (Incus itself stays; lab recipe kept in
  `skills/homelab-vm`).
- Incus services stopped and disabled on `lefish` (parked, config kept; re-enable command in GUIDE).

### Planned
- Tailscale ACLs + 2FA on the Tailscale account (Titan as second factor).
- Photo backup 3-2-1 with restic (local second disk + off-site) and a monthly automated restore test.
- Pure-sine-wave UPS for Starlink, BE3, `lefish` and `home`.
- Hide `/metrics` of the public tesouro API behind the Cloudflare edge.
- Verify inbound IPv6 is blocked from outside; remove passwordless sudo on the Pi.
- Second hardware key (YubiKey 5, FIDO2) and retire the old software SSH keys.

## 2026-12-01 — Network rebuild, `lefish` server, Immich migration, observability
### Added
- **Huawei WiFi BE3** as the home router: LAN `10.10.0.0/24`, DHCP `.100–.250`, firewall on, UPnP off, remote
  management off, auto-update 03:00–05:00. Household Wi-Fi on the main network; cameras + visitors on the isolated
  guest network.
- **`lefish`** (Dell OptiPlex 7050 Micro): reinstalled headless over the network (GRUB netboot + preseed, no USB or
  monitor) with Debian 13 — SSH key-only, Docker, Tailscale, unattended upgrades, sysctl tuning.
- **Immich on `lefish`**: 1 TB HDD in the internal 2.5" bay (SATA 6 Gb/s), Postgres on the SSD, machine learning with
  OpenVINO on the Intel iGPU, `/dev/dri` for Quick Sync. 20 874 assets / 1 user / 21 albums verified after restore.
- **Observability**: Prometheus, Alertmanager, blackbox and Grafana on `home` (the watcher); Loki, ntfy and exporters
  (node, cAdvisor, smartctl, postgres) on `lefish`; Alloy shipping logs from both hosts. SLOs with multi-window
  burn-rate alerts; Watchdog → Healthchecks.io as dead man's switch.
- Health checks per host at 22:30 (Healthchecks.io), weekly Immich `VACUUM ANALYZE`, backup-age metric.
- **Hardware-key SSH** with a Google Titan (`ecdsa-sk`, touch required); `ssh lefish` / `ssh home` aliases.
- `btop` (`topm`) on `lefish`.
- Docs: `REQUIREMENTS.md` (SLOs, RPO/RTO, security), `PLAYBOOK.md` (checklists, runbooks), this changelog.
- Real host configs versioned under `hosts/` (no secrets: tunnel token as `${TUNNEL_TOKEN}`, `.env.example` only).

### Changed
- Starlink Gen 3 switched to **bypass mode** (modem + dish power only).
- `home` no longer depends on the HDD: Docker data-root back on the microSD, Pi-hole config in `~/stacks/pihole`,
  `~/stacks` turned from a symlink into a real directory, `/mnt/storage` removed from fstab.
- Tailscale on `home` switched from userspace to **kernel mode** (`TS_USERSPACE=false`).
- Pi-hole: removed the stale `192.168.1.158` bind; web UI also published on `127.0.0.1`.
- Health check of `home` now covers only the Pi; HDD/Immich checks moved to `lefish`. Ping URLs read from
  `/etc/homelab-health.conf` (never sourced).
- `setup-kernel-tuning.sh` writes `/etc/sysctl.d/99-homelab.conf` (Debian 13 ignores `/etc/sysctl.conf` at boot),
  idempotent, adds `ip_nonlocal_bind`.
- `lefish` uplink moved to the Cat5e cable: 100 → 1000 Mb/s.

### Removed
- TP-Link TL-WR820N (former double-NAT router for cameras and servers) retired.
- Passwordless sudo on `lefish` (temporary setup rule removed).

### Fixed
- `home` Theengs BLE gateway stalled at 2026-12-06 23:43 (`org.bluez.Error.InProgress`, service still "running");
  `systemctl restart bluetooth ble_gateway` fixed it. SensorSemDados alert covers recurrence.
- `lefish` Ethernet negotiated 10 Mb/s (renegotiated, then cable swapped).

### Incidents
- Pi-hole DNS unreachable over Tailscale after the cable swap — [postmortem](docs/postmortems/2026-12-01-pihole-dns-after-cable-swap.md).
- Pi-hole compose truncated during the HDD migration — [postmortem](docs/postmortems/2026-12-01-pihole-compose-overwritten.md).

## 2026-10-22 — Dell as headless work machine
### Added
- Dell OptiPlex used headless as the work box (driven from the phone via mosh/Tailscale/tmux); bootstrap in
  `Mathvdias/dotfiles` (`scripts/bootstrap-dell.sh`). Encrypted secrets vault `Mathvdias/vault` (age) created.

## 2026-09-03 — Raspberry Pi modernization (`home`)
### Added
- Immich (169 GB, without the ML module), Pi-hole, Tailscale, tesouro backend with Cloudflare Tunnel.
- Terminal-first sensors hub (BME280 + Xiaomi BLE via MQTT), `btop`/`lazydocker` aliases.
- BBR + FQ, swappiness tuning, Docker `live-restore` and log rotation, BFQ scheduler for the USB HDD.

### Removed
- CasaOS and its services; Samba, ModemManager and idle rclone loops.
### Fixed
- lefish smartctl-exporter v0.14.0 -> v0.15.0: v0.14 returned HTTP 500 ("unregistered descriptor") whenever the HDD was in
  standby, so the `smartctl` target was down since 2026-12-02. Standby HDD is skipped (not woken) by design.
- `TesouroLatencyHigh` now uses the probe `processing` phase (> 500 ms) instead of total probe time (> 300 ms): the probe
  runs from home via Starlink -> Cloudflare -> tunnel -> Pi, so DNS+TCP+TLS alone took ~230 ms; backend answers in ~2 ms.

