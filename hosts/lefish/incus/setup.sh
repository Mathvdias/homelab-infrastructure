#!/bin/sh
set -e
rm -f /etc/systemd/system/incus-docker-forward.service
cat > /tmp/incus-preseed.yaml <<'P'
config:
  core.https_address: 100.103.182.63:8443
networks:
  - name: incusbr0
    type: bridge
    config: {ipv4.address: 10.20.0.1/24, ipv4.nat: "true", ipv6.address: none}
storage_pools:
  - name: default
    driver: btrfs
    config: {size: 60GiB}
profiles:
  - name: default
    devices:
      root: {path: /, pool: default, type: disk}
      eth0: {name: eth0, network: incusbr0, type: nic}
P
incus admin init --preseed < /tmp/incus-preseed.yaml && rm -f /tmp/incus-preseed.yaml
cat > /etc/systemd/system/incus-docker-forward.service <<'U'
[Unit]
Description=Allow Incus bridge through Docker FORWARD policy
After=docker.service incus.service
Requires=docker.service

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/bin/sh -c 'iptables -C DOCKER-USER -i incusbr0 -j ACCEPT 2>/dev/null || iptables -I DOCKER-USER -i incusbr0 -j ACCEPT; iptables -C DOCKER-USER -o incusbr0 -m conntrack --ctstate RELATED,ESTABLISHED -j ACCEPT 2>/dev/null || iptables -I DOCKER-USER -o incusbr0 -m conntrack --ctstate RELATED,ESTABLISHED -j ACCEPT'

[Install]
WantedBy=multi-user.target
U
systemctl daemon-reload && systemctl enable --now incus-docker-forward >/dev/null 2>&1
echo "docker-forward: $(systemctl is-active incus-docker-forward)"
incus network list -f csv | grep incusbr0 | cut -d, -f1-4
incus storage list -f csv | cut -d, -f1-2
echo "painel: $(incus config get core.https_address)"
#!/bin/sh
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq btrfs-progs >/dev/null 2>&1 && echo "btrfs-progs: $(btrfs --version)"
incus network show incusbr0 >/dev/null 2>&1 || incus network create incusbr0 ipv4.address=10.20.0.1/24 ipv4.nat=true ipv6.address=none
incus storage show default >/dev/null 2>&1 || incus storage create default btrfs size=60GiB
incus profile device show default | grep -q "^root:" || incus profile device add default root disk path=/ pool=default
incus profile device show default | grep -q "^eth0:" || incus profile device add default eth0 nic network=incusbr0 name=eth0
incus network list -f csv | grep incusbr0 | cut -d, -f1-4
incus storage list -f csv | cut -d, -f1-3
incus profile device show default
