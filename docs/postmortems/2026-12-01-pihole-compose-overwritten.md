# Postmortem: Pi-hole compose file truncated during the HDD migration

**Date:** 2026-12-01 · **Duration:** ~4 min of Pi-hole downtime · **Severity:** SEV-3 · **Status:** resolved · Blameless

## Summary
While moving Pi-hole off the HDD, a generated compose file was written to `~/stacks/pihole/compose.yaml` while reading
`/mnt/storage/stacks/pihole/compose.yaml`. Both paths were the same file, so the shell redirect truncated the source to
0 bytes before it was read. Pi-hole (tailnet DNS) stayed down until the file was reconstructed.

## Root cause
`~/stacks` was a **symlink** to `/mnt/storage/stacks` (an undocumented leftover from an older setup). The migration
assumed `~/stacks` lived on the microSD. A second effect: the "copy to the SD card" of Pi-hole's data actually landed
back on the HDD.

## Resolution
The original compose was rebuilt from an earlier read of it, `~/stacks` was replaced by a real directory on the SD
card, Pi-hole was started from there, and the stray 1.1 GB copy on the HDD was removed.

## What went well
* The file content had been read and logged minutes earlier, so recovery was exact.
* A dependency scan before the migration had already flagged the HDD paths.

## Action items
| Action | Status |
| :--- | :--- |
| Check `readlink -f` / `df` of every path before writing during migrations (runbook step) | ✅ adopted |
| Never redirect into a path derived from the same source (`sed src > dst` where dst may alias src) | ✅ adopted |
| All host configs versioned in `hosts/` so a lost file can be restored from Git | ✅ done (PR #1) |
