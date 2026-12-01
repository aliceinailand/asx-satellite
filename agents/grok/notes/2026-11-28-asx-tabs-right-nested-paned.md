# Tabs on Right — nested GtkPaned three-pane (2026-11-28)

## Correction
Earlier “Right” was a child swap (`main | full column`). That moved containers
with the tabs. Alice rejected CSS/`rtl` hacks and the swap. Real shape is a
**nested GtkPaned** (three-pane).

## Layout
```
outer GtkPaned (horizontal)
  start = rail (nav + foot/containers/scorpion/menu)  ← stays LEFT
  end   = inner GtkPaned (horizontal)
            start = main (topbar/header/stage/WebView)
            end   = tabs_pane (vertical tab list)     ← RIGHT
```

## Code
- `window/column.rs`: expose `head_chrome`, `tabs_pane`, `foot_chrome` for reparent.
- `window/mod.rs` `Ui::set_layout`:
  - Left/Top: reassemble classic vertical `column.widget` then `column | main`.
  - Right: build nested paneds; `right_tabs_host` wraps tabs so min-width sticks;
    divider place retries at idle + 50/120/250/500 ms.
- Settings / menu / `tabs.position=right` / Ctrl+Shift+S cycle already had Right.
- **No** CSS `direction:rtl`, overlays, or absolute positioning.
- WebKitGTK has no `set_scrollbar_position`; page scrollbars stay overlay-in-content.

## Evidence
- Right (`COPPER_WORLD=righttest`): purple rail ~0–240, Cosmic webview mid,
  purple tabs ~1040–1280. Crop shows New Tab + workspace strip on the right.
  `/tmp/asx-tabs-right-v4.png`
- Left restore: purple only on the left (~0–256), Cosmic to the right edge.
  `/tmp/asx-tabs-left-v2.png`

## MCP
Struck from deferred list — Copper already ships MCP (`copper-mcp`). Done, not a feature to build.

## Next ship (Alice list, MCP removed)
1. Right tabs — **SHIPPED this note**
2. Freeze tabs
3. Data metrics
4. Kill switch
5. Corporate UDP detection
6. uBlock (~2 hr)
7. WebKit WebRTC fork patch
8. Momentum new tab + metrics
