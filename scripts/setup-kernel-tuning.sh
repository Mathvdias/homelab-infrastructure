#!/usr/bin/env bash
# Homelab kernel tuning (idempotent).
# Debian 13 no longer reads /etc/sysctl.conf at boot, so settings live in /etc/sysctl.d/.
set -euo pipefail

CONF=/etc/sysctl.d/99-homelab.conf
echo "===> Writing ${CONF}"
sudo tee "$CONF" >/dev/null <<'SYSCTL'
# homelab-infrastructure / setup-kernel-tuning
# 1. Google BBR congestion control + FQ
net.core.default_qdisc = fq
net.ipv4.tcp_congestion_control = bbr
# 2. 24/7 server: swap less, keep inode/dentry caches longer
vm.swappiness = 10
vm.vfs_cache_pressure = 50
# 3. File descriptors and listen backlog
fs.file-max = 2097152
net.core.somaxconn = 4096
# 4. Let containers publish ports on the Tailscale IP before tailscale0 is up at boot
net.ipv4.ip_nonlocal_bind = 1
SYSCTL

sudo sysctl --system >/dev/null
sudo sysctl net.ipv4.tcp_congestion_control vm.swappiness net.ipv4.ip_nonlocal_bind
echo "===> Kernel tuning applied (persists across reboots)."
