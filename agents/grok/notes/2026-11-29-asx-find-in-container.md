# Find in Container (2026-11-29)

## What
Phrase find across **active tabs in the active container only**. Local, deterministic, zero network / bridge / LLM.

## Why (scope)
Same principle as FactSheet-first: do not search more than the current attention boundary. Other containers and sleeping/crashed/blank tabs are skipped. Status line states how many active tabs were searched in which container.

## Surface
- Module: `crates/copper-app/src/features/asx_find/mod.rs`
- Panel: **Find in Container** (same panel family as Search All Tabs / Reason)
- Shortcut: **Ctrl+Alt+F** (Ctrl+F stays Find in Page; Ctrl+Shift+F stays Search All Tabs)
- Palette: “Find in Container”
- Flag: `features.find_in_container` default **ON**

## Behaviour
1. Enumerate tabs whose `space == current_space_id`.
2. Keep only active: not sleeping, live `PageSlot`, not crashed, not `failed_url`, not blank/newtab.
3. Per tab: JS `document.title + body.innerText` when `readyState` is interactive/complete; reject empty/thin error shells.
4. Case-insensitive substring; first-match context ~60 chars; global cap **200** matches (status shows truncated).
5. Result row click → `select` that tab and close panel.

## Tests
`cargo test -p copper-app asx_find --lib` — 7 unit tests (container scope, active filter, match/cap, unicode).

## Install
`~/.local/bin/asx-satellite` — **Restart** to load.
