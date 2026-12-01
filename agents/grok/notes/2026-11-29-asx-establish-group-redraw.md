# Establish Group tab chrome redraw (2026-11-29)

## Symptom
**Establish Group** (and other assign paths) did not redraw group chrome (parent mark, chevron, child indent) until the window lost and regained focus.

## Cause
`Browser::set_group` emitted only `TabChanged`. Shell flush maps that to `column`/`topbar` `update_tab`, which patches title/favicon and skips group-role chrome. Leaving the window forced a full rebuild.

## Fix
1. **`copper-core` `Browser::set_group`** — also emit `RowChanged { space: None }` and `RowChanged { space: Some(space) }` so flush sets `refresh.tabs` and rebuilds tab chrome.
2. **`copper-shell-core` `agents/groups.rs`**
   - Hoist `ALL` groups cache to module-level `thread_local` (was function-local inside `all()`, so `assign`/`assign_id` could not clear it → compile E0425).
   - Clear `NAMES` + `ALL` on `assign`, `assign_id`, `dissolve`, `toggle`, and folder sync writes.
   - Keep explicit `ShellView::refresh(tabs: true)` after assign paths.

## Install
`cargo build --release -p copper-app` → `~/.local/bin/asx-satellite` (+ `copper`). Restart Satellite to load the new binary.
