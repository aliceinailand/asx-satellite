# Chrome: Search icon + Alison Scorpion rename + group indent (2026-11-29)

## Ask
Search icon for Find/Search All Tabs; menu “Agent sidebar” → “Alison Scorpion”; Elaborate (in group) looks separate — indent into group.

## Done
- Top bar + left workspace strip: `system-search-symbolic` → `win.search-all-tabs` (Ctrl+Shift+F still works).
- `addons::SLOT_NAME` = **Alison Scorpion** (menu, palette, pane title, Settings copy).
- Top-bar group children: `in-group` + `group-child` + `margin_start(14)`; live child keeps purple+gold rails so selection doesn’t look like a lone tab.

## Install
`~/.local/bin/asx-satellite` — Restart.

## Parked (same message)
Offline save + History/Telemetry/Inactivity/Acquire design: `2026-11-29-asx-offline-history-acquire-design-park.md`.
