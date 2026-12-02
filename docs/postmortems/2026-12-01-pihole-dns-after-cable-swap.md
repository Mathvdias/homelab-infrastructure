# Postmortem: Pi-hole DNS unreachable over Tailscale after a cable swap

**Date:** 2026-12-01 · **Duration:** ~10 min · **Severity:** SEV-3 (tailnet DNS only) · **Status:** resolved · Blameless

## Summary
After swapping Ethernet cables between `lefish` and `home` (to give `lefish` the Cat5e link), DNS queries to Pi-hole
over Tailscale (`100.92.173.88:53`) timed out. SSH over Tailscale kept working, which made the failure look partial.

## Impact
Any tailnet device using Pi-hole as DNS failed name resolution. No data loss. Public services unaffected.

## Root cause
The Tailscale container on `home` ran in **userspace mode** (image default, `TS_USERSPACE=true`): there is no
`tailscale0` interface; tailnet traffic is terminated in netstack and forwarded to `127.0.0.1:<port>`. After the link
flap, netstack's UDP forwarding to `127.0.0.1:53` kept timing out and did not recover on its own.
Contributing factor: the Pi-hole web UI was only published on the Tailscale IP, never on `127.0.0.1`, so it was
unreachable in userspace mode all along (latent bug, found during this incident).

## Timeline (UTC-4)
* 19:50 Cables swapped; `lefish` renegotiates at 1000 Mb/s.
* 19:52 Post-change check: Immich OK, Pi-hole DNS over Tailscale times out.
* 19:55 Pi-hole verified healthy locally (resolves on `127.0.0.1`, all upstreams answer).
* 19:58 Pi-hole recreated: no change → fault isolated to the Tailscale path.
* 20:00 `docker restart tailscale` → DNS restored. Web UI still failing → published on `127.0.0.1` too → fixed.

## What went well
* A post-change verification checklist caught it within minutes.
* Isolation by layers (container → localhost → tailnet) found the faulty hop quickly.

## Action items
| Action | Status |
| :--- | :--- |
| Run Tailscale in kernel mode (`TS_USERSPACE=false`) on `home` | ✅ done (PR #1) |
| Publish Pi-hole UI on `127.0.0.1` as well | ✅ done (PR #1) |
| Blackbox probe for Pi-hole DNS over the tailnet, with alert | ⏳ observability stack |
