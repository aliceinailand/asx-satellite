# Cross-window tab move + context menus (shipped)

**Date:** 2026-11-28  
**Binary:** `~/.local/bin/asx-satellite` / `~/.local/bin/copper` (same build)

## What shipped

Two Satellite windows are two processes (`COPPER_WORLD=asx` → non-unique). Tabs can move between them via:

1. **Drag-and-drop** — payload `asx-tab-v1:` + JSON `{id,url,title,pid}`; destination imports URL+title; source closes only when MOVE succeeds **and** payload pid ≠ local pid.
2. **Move to window…** — tab menu submenu of other live windows (session D-Bus rendezvous).

### D-Bus

- Name: `com.alison.ASX.Window{pid}`
- Path: `/com/alison/ASX/Window`
- Interface: `com.alison.ASX.TabTransfer`
  - property `Title` (window title)
  - method `ReceiveTab(s url, s title) → b`

Released on window close and app shutdown.

### Context menus (click-target labels)

| Surface | Labels |
|---|---|
| Tab pill / sidebar row | **Inspect Tab**, **View Tab Source**, **Move to window…** |
| Page WebView | stock Copy/Cut/Paste + **Inspect Element** + **View Source** |

Blank / `about:` / `copper:` URLs are not offered for cross-window move (local reorder still works).

## Verification

- `cargo test -p copper-app --lib tab_` — 9 passed (encode/decode/resolve + rendezvous helpers).
- Live smoke: two processes owned `com.alison.ASX.Window{pid}`; `Properties.Get Title` returned; `ReceiveTab` callable.
- Manual UI: open two Start Menu Satellites → drag a tab across / use **Move to window…**; right-click tab vs page for label check.

## Files

- `window/tab_transfer.rs`, `window/tab_rendezvous.rs`
- DnD: `tabs.rs`, `column.rs`, `topbar.rs`
- Menus/actions: `tabs.rs`, `actions.rs`, `features/mod.rs`, `features/asx_content/mod.rs`
- Register/release: `features/mod.rs`, `app.rs`

## Non-goals (still deferred)

History/pin/group/cookies across processes; multi-Shell in one process; Summarize Phase 5; Proton gate; CF/trippy.
