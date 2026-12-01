# ASX Phase 4 slice — Activity Log (2026-11-28)

## Shipped
- **Activity Log** (`features.activity_log`, default ON): 5s glib tick credits active-tab host into `~/.config/asx-satellite/activity.json`; rolls domains on local day change; skips Incognito/private.
- **UI**: command palette **Activity…** → side panel (sorted by time, per-site reset, Clear today).
- **Alerts** (`features.alerts`, default OFF): toast once/day/domain when threshold crossed (default 1h; optional `alerts` map in JSON).
- **Blocks** (`features.blocks`, default OFF): stub toast only — *"Blocks coming — hard blocking not enabled yet"* (no navigation block).
- **Per-site**: tab menu **Reset activity for this site** when `features.per_site_data` ON.
- Binary: `~/.local/bin/asx-satellite` (+ `copper` alias).

## How to open
1. Enable Activity Log in Settings → Features (on by default).
2. Command palette → **Activity…**, or action `show-activity`.
3. Browse normally; panel updates while open.

## Gaps (next)
- Alerts: no UI to set per-domain thresholds yet (edit `activity.json` `alerts` map).
- Blocks: hard block / interstitial not implemented.
- No focus-loss pause (idle credits while window focused on a tab even if user AFK).
- History of prior days not archived (reset on day roll).
