---
name: homelab-vm
description: Create and manage VMs, system containers and labs (e.g. k3s/Kubernetes) with Incus on lefish. Use when the user wants a VM, a "VPS" at home, a lab environment, a test machine, Kubernetes practice, or to snapshot/stop/delete one.
---

# VMs and labs on lefish (Incus)

**State: Incus is DISABLED since 2026-12-01 (0 instances).** Before using it, start it (sudo):
`systemctl enable --now incus.socket incus.service incus-startup.service incus-user.socket incus-lxcfs.service`.
To park it again: `systemctl disable --now` the same units. Config, pool and certificate trust are kept.

Incus 7.7 (Zabbly repo). Pool `default` (btrfs, 60 GiB, SSD), bridge `incusbr0` 10.20.0.0/24 with NAT.
Web UI: https://100.103.182.63:8443/ui/ (Tailscale only, browser TLS certificate). User `matheus` is in `incus-admin`
(no sudo needed for `incus` commands).

## Create
* VM: `incus launch images:debian/13/cloud <name> --vm -c limits.cpu=2 -c limits.memory=4GiB -d root,size=20GiB`
* System container (lighter): same without `--vm`.
* Wait until ready: `incus exec <name> -- true`. Shell: `incus exec <name> -- bash`.
* Budget: lefish has ~13 GiB free RAM; keep Immich headroom (leave ≥ 4 GiB free).

## Expose a VM port to the tailnet
VMs only support NAT proxies and need a static IP:
```
incus config device override <name> eth0 ipv4.address=10.20.0.X
incus config device add <name> <dev> proxy listen=tcp:100.103.182.63:PORT connect=tcp:10.20.0.X:PORT nat=true
```
Forwarding from tailscale0 to incusbr0 is allowed by `incus-docker-forward.service` (Docker sets FORWARD to DROP).

## Installing software inside a VM
Never `curl | sh`. Download the installer to a file, review it, download binaries and verify their SHA-256
against the official release, then run. Example: the k3s lab install in docs/GUIDE.md.

## k3s lab (recipe; deleted 2026-12-01, recreate on request)
1. `incus launch images:debian/13/cloud k3s-lab --vm -c limits.cpu=2 -c limits.memory=4GiB -d root,size=20GiB`
2. Download https://get.k3s.io to a file and review it; download `k3s` + `sha256sum-amd64.txt` from the latest
   GitHub release and compare hashes; push both into the VM; `install -m 755 k3s /usr/local/bin/k3s`; run
   `INSTALL_K3S_SKIP_DOWNLOAD=true INSTALL_K3S_VERSION=<tag> INSTALL_K3S_EXEC='server --tls-san 100.103.182.63 --write-kubeconfig-mode 644' sh install.sh`.
3. Pin the VM IP (`incus config device override k3s-lab eth0 ipv4.address=<ip>`) and add the NAT proxy
   `listen=tcp:100.103.182.63:6443 connect=tcp:<ip>:6443 nat=true`.
4. Copy `/etc/rancher/k3s/k3s.yaml` to the Mac as `~/.kube/config` with the server set to `https://100.103.182.63:6443`
   (only if `~/.kube/config` does not exist; otherwise save as `~/.kube/k3s-lab.yaml`).
Add a worker: create another VM, get the token with `incus exec k3s-lab -- cat /var/lib/rancher/k3s/server/node-token`,
install the verified binary and run the reviewed installer with `K3S_URL=https://<server-ip>:6443 K3S_TOKEN=…`.

## Lifecycle
`incus list` · `incus snapshot create <name> <snap>` · `incus snapshot restore <name> <snap>` ·
`incus stop|start|restart <name>` · `incus delete <name> --force` (ask the user first: irreversible).
Record new long-lived VMs in CHANGELOG and docs/GUIDE.md.
