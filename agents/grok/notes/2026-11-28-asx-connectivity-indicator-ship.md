# ASX connectivity indicator — ship

**Date:** 2026-11-28  
**Status:** Shipped in tree (`features/asx_connectivity`).

## What landed

- Pure policy: `NMConnectivityState` → indicator class; force-trigger allowlist; HTTP outcome map; networkd operational map; `force_path`; `scorpion_rgb`.
- NM I/O: ambient `Connectivity` property + `PropertiesChanged`; forced `CheckConnectivity` only via allowlisted path.
- HTTP HEAD/GET fallback to `nmcheck.gnome.org` when checks disabled/unavailable (this host).
- networkd `OperationalState` fallback when NM absent (no portal orange).
- Chrome: **active-container mark** = tinted Alison Scorpion icon in the column foot — **green online**, **red offline**, orange portal/limited. Tooltip includes container name + connectivity. Click forces re-check when red/orange.
- `LoadState::Failed` → network-error force; ordinary Committed/Started do not.

## Flags

- `FEATURE_SUMMARIZE` still default **false**. No Summarize Site / sitemap.

## Verify

```bash
cargo test -p copper-app --lib asx_connectivity
nmcli networking connectivity check
```

Install: rebuild `asx-satellite` → `~/.local/bin/asx-satellite` when the release build finishes.
