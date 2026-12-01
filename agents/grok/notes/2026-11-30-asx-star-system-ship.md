# Star System SHIPPED (0.7.9)

**Naming lock:** Star System (not Bookmarks / Favorites). Satellite stars its constellation.

## Store
- `$XDG_DATA_HOME/asx-satellite/star-system.json` (global; not per-container)
- Fields: id, url, title, favicon, domain, starred_at, note
- Upsert by normalized URL; soft cap 500; no article HTML cache
- Distinct from Reading List (chronological queue + article cache)

## UI
- Actions: `win.toggle-star`, `win.show-star-system`, `win.tab-toggle-star::{id}`
- Toolbar / workspace strip star icon; tab menu Star / Unstar
- Panel: domain-grouped (`◆ domain`), newest-first within domain; Clear All confirms
- Toasts: Added / Removed from Star System

## Tests
`cargo test -p copper-app asx_star_system --lib` — 5 passed (upsert uniqueness, unstar, soft-cap, domain grouping, domain_of).

## Install
`~/.local/bin/asx-satellite` → **0.7.9**. Restart to load.
