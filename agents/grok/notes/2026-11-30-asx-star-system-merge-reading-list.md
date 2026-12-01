# 2026-11-30 — Reading List → Star System merge (0.8.0)

## Done
- One save-for-later: **Star System**. Reading List UI/register is a no-op.
- Data: `star-system.json` + `star-system/{sha}.article.html`; one-time migrate from `reading-list.json` / `reading-list/`.
- Toolbar: single `non-starred-symbolic` → `win.toggle-star` (Ctrl+D). No adjacent bookmark twin.
- Cache-on-star extract; panel Read / Offline (parked) / Export / Clear All.
- Copper Bookmarks palette keeps `user-bookmarks-symbolic` without Ctrl+D.
- Version **0.8.0**; changelog delta `changelogs/0.8.0.md`.
- Installed `~/.local/bin/asx-satellite` → `Alison Scorpion Satellite 0.8.0`.

## Tests
- `cargo test -p copper-app asx_star_system --lib` → 5 passed.
- Release build green.

## Restart
Restart Satellite to load 0.8.0.
