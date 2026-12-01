# ASX Phase 1–3 polish (2026-11-28)

## Shipped
- **Search All Tabs** (`Ctrl+Shift+F`): side panel (History-style), local page.eval + title/URL match, skips Incognito/private. Brave Tab Search / Tab Focus inspiration; content stays on device (stronger privacy than Leo cloud titles).
- **Sessions**: Save (`Ctrl+Shift+S`), list/load/delete, Import/Export, Merge two most recent; tab menu Save Session.
- **Export As**: HTML/TXT/MD via FileDialog (Downloads suggested); tab menu Export submenu.
- **Tab Notes**: `~/.config/asx-satellite/notes.json` per URL; tab menu Note….
- Binary: `~/.local/bin/asx-satellite` (+ copper alias).

## Brave.AI consult
- yolo-chrome / browserops had no connected tabs this turn; reasoned from Brave Help (Tab Focus, Multi-Tab Context).
- Decisions: panel overlay over modal; skip private; local-only; Enter-to-search (async eval) rather than every keystroke.

## Next
- Phase 4: Activity Log → Alerts (toast thresholds) → Blocks (separate, default off).
