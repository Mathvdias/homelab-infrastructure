# painel

Página inicial do homelab, renderizada no servidor: Rust + Axum + Askama, imagem `scratch`, ~5 MB de RAM.

- Lê Prometheus e Alertmanager em `127.0.0.1` (por isso `network_mode: host` no Pi `home`).
- A cada 30 s atualiza em segundo plano: status/latência dos links com `check`, clima da casa (MQTT → mqtt2prometheus),
  números do Pi-hole, CPU/RAM/disco/temperatura dos hosts e alertas ativos. A página só lê esse retrato, então abre na hora.
- Clima de fora: Open-Meteo, em cache por 15 min.
- Sem JavaScript; a página se recarrega sozinha a cada 30 s.

## Deploy (no `home`)
```sh
rsync -a --exclude target apps/painel/ home:~/stacks/painel/
ssh home 'cd ~/stacks/painel && cp -n config.example.toml config.toml && docker compose up -d --build'
```
A compilação no Pi 4 leva alguns minutos na primeira vez (cache do cargo fica no BuildKit).

## Testes
`docker run --rm -v "$PWD":/src -w /src rust:1-alpine sh -c 'apk add -q musl-dev && cargo test'`
