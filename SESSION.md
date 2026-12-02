# ASX Satellite — Session State

## Current version
0.8.29

## Shipped this window
- Tab pin icon (always-visible Pin/Unpin) — 0.8.29
- Aa left of New Container + + Settings › Accessibility — 0.8.28
- Aa + TTS on left-rail foot — 0.8.27
- Accessibility Aa modal (Brave Tier-1) — 0.8.26
- Brave TTS pattern on Read to Me — 0.8.25

## In progress / next
1. Multi-agent registry in `agent.json`
2. Tier-2 a11y (voice commands, live captions, translation) — parked

## Key paths
- `crates/copper-app/src/window/tabs.rs` (`pin_toggle_button`)
- `crates/copper-app/src/window/column.rs` / `topbar.rs`
- Binary `~/.local/bin/asx-satellite`
- Note: `agents/grok/notes/2026-12-02-asx-tab-pin-icon.md`
