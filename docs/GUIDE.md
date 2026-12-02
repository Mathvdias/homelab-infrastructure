# Guia do homelab

Tudo o que existe, onde fica e como usar — à mão ou pedindo ao Claude / Antigravity (agy).

## 1. Mapa rápido

| O quê | Onde | Como acessar |
| :--- | :--- | :--- |
| Fotos (Immich) | lefish | http://100.103.182.63:2283 (app do celular: esse endereço) |
| Painéis (Grafana) | home | http://100.92.173.88:3000 — senha no Keychain "grafana homelab (admin)" |
| Alertas no celular (ntfy) | lefish | app ntfy → servidor `http://100.103.182.63:8090`, tópico `homelab-alertas` |
| VMs e labs (Incus) | lefish | **desligado** — religar: `sudo systemctl enable --now incus.socket incus.service incus-startup.service incus-user.socket incus-lxcfs.service`; depois https://100.103.182.63:8443/ui/ |
| DNS com bloqueio de anúncios (Pi-hole) | home | http://100.92.173.88:8080/admin |
| Monitor no terminal | ambos | `ssh lefish` → `topm` · `ssh home` → `topm` |
| Vigia externo | Healthchecks.io | checks "lefish", "Le Fishe au Chocolat" (Pi), "monitoramento (Pi watchdog)" |
| Configuração e histórico | GitHub | `Mathvdias/homelab-infrastructure` (CHANGELOG, PLAYBOOK, REQUIREMENTS) |

Tudo isso só funciona com o **Tailscale ligado** no aparelho. Da internet e da rede da casa, nada é acessível.

## 2. Entrar nos servidores
* `ssh lefish` ou `ssh home` — toque na chave Titan quando piscar.
* Sem a Titan (emergência), do Mac na rede de casa: `ssh matheus@10.10.0.111` / `10.10.0.109`.
* `sudo` no lefish pede a senha (Keychain "lefish servidor (matheus)"); no Pi não pede.

## 3. Pedir coisas ao Claude ou ao agy
As skills ficam em `skills/` deste repo, ligadas em `~/.claude/skills` (Claude Code) e copiadas para
`~/.gemini/config/skills` (agy). Basta pedir em português:

| Você diz | Skill usada | O que acontece |
| :--- | :--- | :--- |
| "instala o Vaultwarden no homelab" | `homelab-service` | stack com portas só no Tailscale, `.env`, sonda no Prometheus, repo + changelog |
| "cria uma VM de teste com 2 GB" | `homelab-vm` | VM no Incus, IP fixo, acesso pelo Tailscale se pedido |
| "adiciona um worker no k3s" | `homelab-vm` | nova VM + instalação verificada do k3s agent |
| "como está o homelab?" / "chegou um alerta" | `homelab-ops` | checagem completa e o runbook certo |
| "me ensina SRE com isso" | `homelab-sre` (dotfiles) | modo mentor |

No agy: `agy` e o mesmo pedido. Para rodar sem interação: `agy -p "verifique a saúde do homelab seguindo a skill homelab-ops"`.
Depois de mudar uma skill no repo, recopie para o agy: `cp -R skills/* ~/.gemini/config/skills/`.

## 4. Receitas manuais

### Novo serviço Docker
```bash
ssh lefish
mkdir -p ~/stacks/meu-servico && cd ~/stacks/meu-servico
# compose.yaml com ports: ["100.103.182.63:PORTA:PORTA"] e .env para segredos
docker compose up -d && docker compose logs -f
```
Depois: sonda em `hosts/home/monitoring/prometheus.yml`, cópia do compose em `hosts/lefish/`, linha no CHANGELOG.

### Nova VM
```bash
ssh lefish
incus launch images:debian/13/cloud minha-vm --vm -c limits.cpu=2 -c limits.memory=2GiB -d root,size=20GiB
incus exec minha-vm -- bash
incus snapshot create minha-vm antes-de-mexer     # e "incus snapshot restore minha-vm antes-de-mexer"
incus delete minha-vm --force                      # apaga de vez
```

### Laboratório Kubernetes (removido em 2026-12-01, recriar quando quiser)
Para recriar, peça "cria o laboratório k3s" (skill `homelab-vm`). Depois de pronto:
```bash
kubectl get nodes
kubectl create deployment hello --image=nginx:1.27 && kubectl get pods -w
kubectl delete deployment hello
```
Como o k3s foi instalado (para repetir em outro nó): script oficial baixado e revisado, binário baixado do
release oficial com o SHA-256 conferido contra `sha256sum-amd64.txt`, depois
`INSTALL_K3S_SKIP_DOWNLOAD=true INSTALL_K3S_VERSION=v1.37.2+k3s1 sh install.sh`. Nunca `curl | sh`.

## 5. Quando algo dá errado
1. Olhe o painel **Homelab · SLOs e saúde** no Grafana (sondas, alertas, logs com erro).
2. Siga o runbook em `docs/PLAYBOOK.md` (Immich caiu, DNS falhou, alerta chegou, firewall trancou algo, HD com SMART…).
3. Resolvido? Postmortem curto em `docs/postmortems/` e linha no CHANGELOG.

## 6. Segurança em uma página
* Nenhuma porta aberta no roteador; só a API do tesouro é pública, via Cloudflare Tunnel.
* Firewall em cada servidor: a rede da casa não alcança nada (só o Mac, por SSH, em emergência).
* Câmeras e visitas isoladas na rede de convidados do BE3.
* SSH só por chave (Titan para o dia a dia); serviços só no Tailscale ou em 127.0.0.1.
* Segredos fora do Git; o repositório é público.
* Pendente: ACLs + 2FA no Tailscale, backup 3-2-1 das fotos, nobreak.
