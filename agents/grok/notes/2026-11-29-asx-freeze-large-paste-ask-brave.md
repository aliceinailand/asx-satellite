# ASX Satellite freeze — large page paste into Ask Brave (2026-11-29)

## Report
UI frozen, window still painted. Pinpoint: after large copy of an entire page during Brave.ai / Ask Brave context discussion.

## Live check (while hung)
- PID `2101435` `asx-satellite` idle (`futex_do_wait`, ~1% CPU, ~323 MB RSS) — not spinning, not OOM.
- Title: **Ask Brave — Alison Scorpion Satellite**.
- No D/Z children; autosave still writing. Bridge on `:4123` (not `:4124`).
- Process later gone (quit/kill); no OOM kill in dmesg.

## Likely cause
WebKit (Ask Brave / Leo **web** UI in a tab) blocking on a **huge clipboard paste** into the chat contenteditable. GTK keeps the last paint → “frozen but painted.” Not the splash center/`sleep` path (wrong moment).

## Workaround
Restart Satellite. For context, paste a short excerpt (or Deep Thought Brief / Content export) instead of Ctrl+A whole-page dump.

## Optional later fix
Paste-size guard / truncate toast when clipboard text ≫ N KB before WebKit inserts it. Not shipped this turn.
