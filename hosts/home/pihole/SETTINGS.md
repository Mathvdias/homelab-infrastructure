# Pi-hole settings (pihole.toml / gravity.db) — home

Not stored as files here because pihole.toml contains password hashes. Re-apply with `pihole-FTL --config`.

| Key | Value |
| :-- | :-- |
| dns.upstreams | 172.31.53.53#53 = `unbound` container (2026-12-09), which forwards over DNS-over-TLS to Quad9 dns11 (9.9.9.11 / 149.112.112.11 @853, malware blocking + ECS; ECS derived from the TLS source IP, `o-o.myaddr.l.google.com` TXT confirms). Before: plain UDP 53 to the same Quad9 IPs, so Starlink saw every domain. ECS kept on purpose: without it Instagram CDN mapped to 57–137 ms nodes vs ~36 ms. Rollback: `pihole-FTL --config dns.upstreams '["9.9.9.11","149.112.112.11"]'` |
| dns.dnssec | true |
| dns.listeningMode | ALL (ports bound only to 10.10.0.109, Tailscale IP and 127.0.0.1) |
| database.maxDBdays | 30 (SD card wear) |
| database.DBinterval | 300 s |
| webserver.api.app_pwhash | app password used by pihole-exporter (`.env.exporter` on host) |

## SafeSearch (dns.hosts, everyone)
A + AAAA local records, so Tailscale clients on IPv6 networks are covered too:
- Google `www.google.com`, `google.com`, `www.google.com.br`, `google.com.br` → 216.239.38.120 / 2001:4860:4802:32::78 (forcesafesearch)
- YouTube: **not restricted** (removed 2026-12-08). Restricted Mode, even Moderate, always hides comments and the
  `youtubei.googleapis.com` override made the apps hang. Use Restricted Mode per account/device instead.
  Old records backed up on home: ~/backups/pihole-dns-hosts-20261208.txt
- Bing `www.bing.com`, `bing.com` → 150.171.27.16 / 2620:1ec:33::16 (strict.bing.com)
- DuckDuckGo `duckduckgo.com`, `www.duckduckgo.com` → 191.235.126.53 (safe.duckduckgo.com), AAAA `::`
Bing/DDG IPs are not anycast-stable like Google's: re-resolve `strict.bing.com` / `safe.duckduckgo.com` if they break.
After changing dns.hosts run `pihole reloaddns` (cached upstream answers otherwise mix in).

## Adlists
OISD big · StevenBlack · OISD NSFW · Hagezi TIF medium · Hagezi DoH (adblock/doh.txt, does NOT include Tailscale) ·
StevenBlack gambling · BlocklistProject gambling. Regex deny: Cassino (whole words), Bets brands, Tigrinho, `bet.br`.
gravity.db deletes: remove gravity/antigravity/adlist_by_group rows first (foreign keys).
