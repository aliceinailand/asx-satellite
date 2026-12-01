# ClearURLs + speculative warm-up v1 + full-page shot — SHIPPED

**Date:** 2026-11-28

## ClearURLs (`features.clear_urls`, default ON)
- `copper_core::clear_urls::strip_tracking` — utm_*, fbclid, gclid, msclkid, …
- Applied in `Browser::open_tab`, `Shell::open` / `navigate`, and in-page `decide-policy` rewrite
- Unit tests in `clear_urls.rs`

## Speculative warm-up v1 (`features.speculative_warmup`, default ON)
- `~/.config/asx-satellite/visit_stats.json` host counts on Load Finished (skips private/Incognito)
- DIY DNS warm (top 20 hosts) when opening a named session
- PrefetchCache / prerender / fork expose still design-only

## Full-page screenshot (`features.full_page_shot`, default ON)
- Menu / palette / Ctrl+Shift+P → WebKit `FullDocument` snapshot → PNG save dialog

## Also shipped same day (batch 2)
- **Dark Reader** (`features.dark_reader`): CSS invert; Ctrl+Alt+D per site; palette global; `dark_reader.json`
- **New Tab** (`features.newtab`): Cosmic clock + session list HTML on about:blank
- **Vimium keys** (`features.vimium`): Alt+J/K next/prev, Alt+T new, Alt+X close, Alt+U reopen, Alt+G / Alt+Shift+G first/last

## Install
`~/.local/bin/asx-satellite` (+ `copper`). Quit and relaunch.
