# Context menu — Inspect + View Source at bottom (2026-11-29)

## Ask
Page right-click: **View Source** underneath **Inspect Element**; move that pair to the absolute bottom below everything else. Settings can still grow later. Alice personal review of Features 21–24 after.

## Shipped
- **Page WebView context** (`features/mod.rs` `ensure_page_context_items`):
  - Remove stock Inspect (and any prior View Source) from mid-menu.
  - Append ASX tools: Dark Mode / Screenshot / Reading Mode (separator once).
  - Bottom: separator → **Inspect Element** → **View Source**.
- **Tab row menu** (`window/tabs.rs`): **Inspect Tab** / **View Tab Source** moved out of the top Reload section into a final section after Close.

## Parked (Alice chose context-menu-only this turn)
Feature 21 Reading Mode v2 (blur card / A− A A+ / Read) · 22 Zoom UI badge · 23 Read to Me · 24 Accessibility Suite — design text in chat; enhance from existing reader modal + zoom shortcuts after personal review. Do not build Settings Accessibility panel until front/right-click menus lock clears further.

## Install
`~/.local/bin/asx-satellite` (release copper-app).
