# Native feature parity (vs Chrome extensions) + VPN — design lock

**Date:** 2026-11-28  
**Status:** Design / roadmap. No code in this note.

## Principle

Prefer **native ASX features** over a Chromium extension marketplace. WebKitGTK has no Chrome extension API; rebuild the high-ROI behaviors in-process.

## Extension → native map (priority)

| # | Feature | Effort | Status / approach |
|---|---|---|---|
| 1 | **ClearURLs** (strip `utm_`, `fbclid`, `gclid`, …) | ~1 h | `decide-policy` / navigate rewrite |
| 2 | **GoFullPage** screenshot | ~3 h | `take_snapshot` + scroll loop → PNG/PDF |
| 3 | **Dark Reader** per-site / global | ~1 d | UserContent CSS / script world; tab-menu toggle |
| 4 | **Momentum**-style new tab | ~2 h | `file://` newtab.html (clock, last session) |
| 5 | **Vimium**-ish keys | ~1 d | j/k, gg/G, t, … — differentiate from stock Copper |
| 6 | **uBlock**-class blocking | ~2–3 d | Network filter + `~/.config/asx-satellite/blocklist.txt` |
| 7 | Password manager | ~3–5 d | libsecret / `pass` / Bitwarden API (not Chrome ext) |
| 8 | VPN / Compatibility Container | ~1–2 w | See below |

Already covered in product: Sessions + Hibernation ≈ OneTab+; Export As / Tab Notes ≈ clipper 80%.

Defer: Grammarly/Leo summarize (FEATURE_SUMMARIZE OFF), SponsorBlock (YouTube-specific).

## VPN

**Proton browser extension** = Chromium proxy tunnel (HTTPS relay), GPL-3.0 — does **not** install on WebKitGTK.

| Option | Fit |
|---|---|
| A Proton desktop app + system VPN | Works; affects whole machine |
| B Native browser proxy like Proton ext | Rebuild in fork; high cost |
| C **WireGuard per Container** | Preferred — Compatibility Container lane |

**v1 VPN design (C):** container fields `vpn_enabled` + `vpn_server`; `wg-quick`/`libwg` + SOCKS/route that container’s `WebKitNetworkSession`; scorpion/foot badge when routed. Free-tier Proton countries not replicated without their API or own VPS (~$5/mo).

Skip Proton-specific for v1; WireGuard per-container is more flexible and matches Copilot “Compatibility Container.”

## Related

- Speculative warm-up: `2026-11-28-asx-speculative-warmup.md`
- Naming Container+Satellite: `2026-11-28-asx-splash-and-naming.md`
- Inventory: `2026-11-28-asx-brave-copilot-feature-inventory.md`
