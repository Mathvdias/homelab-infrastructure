---
name: homelab-ops
description: Operate Matheus's homelab (hosts lefish and home): health checks, post-change checklist, incidents, firewall, docs/changelog discipline and the safety rules learned in production. Use for any question or change involving lefish, home (Raspberry Pi), Immich, Pi-hole, Grafana/Prometheus, Tailscale, the BE3 router or the homelab-infrastructure repo.
---

# Homelab operations

Source of truth: `~/Developer/homelab-infrastructure` (README, CHANGELOG, docs/REQUIREMENTS.md, docs/PLAYBOOK.md,
docs/GUIDE.md, hosts/<host>/...). Read the relevant doc before acting.

## Hosts and access
| Host | Tailscale | LAN | Role |
| :--- | :--- | :--- | :--- |
| lefish (Dell OptiPlex) | 100.103.182.63 | 10.10.0.111 | Immich, Loki, ntfy, exporters, Incus VMs |
| home (Raspberry Pi 4) | 100.92.173.88 | 10.10.0.109 | Prometheus, Alertmanager, Grafana, Pi-hole, tesouro API |

* Automation: `ssh -o BatchMode=yes matheus@<tailscale-ip>` (Mac key via ssh-agent). The user logs in with `ssh lefish` / `ssh home` (Titan key, touch).
* LAN SSH is firewalled except from the Mac (break-glass). Always prefer Tailscale IPs.
* `home` has passwordless sudo; `lefish` needs the password from the Mac Keychain item "lefish servidor (matheus)":
  copy a script to the host and run `security find-generic-password -s "lefish servidor (matheus)" -w | ssh ... 'sudo -S -p "" sh /tmp/script.sh'`.
  Never feed the password through a helper that also redirects stdin for data.

## Health check (run before and after any change)
1. `docker ps` on both hosts: everything Up/healthy.
2. Prometheus on home: `curl -s 127.0.0.1:9090/api/v1/targets` → all `up`; `probe_success` = 1 for immich, tesouro-api, pihole-dns, grafana.
3. Alertmanager: only `Watchdog` firing.
4. Healthchecks.io "monitoramento (Pi watchdog)" pinged in the last minutes.

## Safety rules (each one came from a real incident)
* Before writing during a migration: `readlink -f` and `df` every source and destination (a symlink truncated a file once).
* Never `cmd src > dst` when dst may alias src.
* `ssh -n` discards stdin: never combine it with a heredoc script.
* Never run `curl … | sh`. Download, review, verify checksums, then run.
* Firewall changes: apply with a timed rollback (`sleep 120; [ -f /tmp/fw-ok ] || nft delete table inet homelab`), verify from Tailscale AND from another LAN host, then `touch /tmp/fw-ok` and persist in `/etc/nftables.d/homelab.nft`.
* Secrets never go to the public repo: `.env` stays on the host, commit `.env.example`; Healthchecks URLs live in `/etc/homelab-health.conf`.
* Do not touch TIIMS or other client projects from homelab work unless the user asks.
* Commits: English, Conventional Commits, no Co-Authored-By / Generated-with lines.

## After every change
1. Update `hosts/<host>/…` in the repo with the real deployed file.
2. Add a line under `## [Unreleased]` in `CHANGELOG.md`.
3. New failure mode? Add a runbook to `docs/PLAYBOOK.md`. Incident? Postmortem in `docs/postmortems/` within 48 h.
4. Commit and push (branch + PR if on main).
