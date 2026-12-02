# Homelab — Requirements (SRE baseline)

Scope: our own infrastructure only (`lefish`, `home`, Huawei BE3, Starlink). External services allowed only where
they already exist (Cloudflare Tunnel for the public API, Healthchecks.io as dead man's switch, GitHub for IaC).

## 1. Service Level Objectives (28-day rolling window)

| ID | Service | SLI | SLO | Error budget |
| :--- | :--- | :--- | :--- | :--- |
| SLO-1 | Immich (`lefish`) | probes to `/api/server/ping` over Tailscale that succeed | 99.5 % | ~3 h 21 min |
| SLO-2 | Tesouro API (`api.salvemaria.xyz`) | external probes returning 2xx | 99.5 % | ~3 h 21 min |
| SLO-3 | Tesouro API latency | probes answered in < 300 ms (p95) | 99 % | — |
| SLO-4 | Pi-hole DNS (tailnet) | DNS probes answered | 99.9 % | ~40 min |
| SLO-5 | Immich DB backup freshness | newest dump age | < 26 h, always | — |

Alerting follows multi-window burn rates (fast: 14.4× over 1 h; slow: 6× over 6 h). Page only on SLO burn,
never on raw resource usage.

## 2. Data protection

| ID | Requirement |
| :--- | :--- |
| DATA-1 | Photo library follows **3-2-1**: production HDD + local second disk + one off-site copy. |
| DATA-2 | RPO ≤ 24 h for photos and the Immich DB; RTO ≤ 4 h for Immich on replacement hardware. |
| DATA-3 | Backups are encrypted (restic) and **restore-tested monthly** by an automated job that restores a sample and compares checksums. |
| DATA-4 | Hosts shut down gracefully; a pure-sine-wave UPS protects Starlink, BE3, `lefish` and `home`. |

## 3. Observability

| ID | Requirement |
| :--- | :--- |
| OBS-1 | Metrics: Prometheus on `lefish` (SSD, 30 d), node_exporter + cAdvisor on both hosts, smartctl, postgres and blackbox exporters. |
| OBS-2 | Logs: Loki on `lefish`; Alloy ships logs from both hosts. Nothing writes continuously to the Pi's microSD. |
| OBS-3 | Dashboards in Grafana for the four golden signals per service and SLO / error-budget status. |
| OBS-4 | Alerts via Alertmanager → self-hosted ntfy (reachable over Tailscale) + e-mail. |
| OBS-5 | Dead man's switch: Alertmanager's Watchdog pings Healthchecks.io every minute; silence = monitoring is down. |

## 4. Security

| ID | Requirement |
| :--- | :--- |
| SEC-1 | No inbound ports on the router; public exposure only through Cloudflare Tunnel with a 404 catch-all. |
| SEC-2 | Admin services bind only to the Tailscale IP and/or 127.0.0.1. |
| SEC-3 | SSH key-only, no root login; target: FIDO2 keys on YubiKeys (`ed25519-sk`), two keys enrolled, OTP interface disabled. |
| SEC-4 | No secrets in Git (public repo). Secret scanning (gitleaks/TruffleHog) on every repo, including history. |
| SEC-5 | Container images scanned with Trivy weekly; critical CVEs fixed within 7 days. |
| SEC-6 | Public API does not expose internal endpoints (`/metrics`, debug); external Nuclei scan monthly. |
| SEC-7 | `sudo` requires a password on `lefish`; credentials live in a password manager. |

## 5. Operations

| ID | Requirement |
| :--- | :--- |
| OPS-1 | Every host is rebuildable from this repo (Ansible target). |
| OPS-2 | Every incident gets a blameless postmortem in `docs/postmortems/` within 48 h. |
| OPS-3 | Every change is followed by the post-change checklist in `docs/PLAYBOOK.md`. |
