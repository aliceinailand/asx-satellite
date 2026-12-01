# Reading Mode + Screenshot modals (front menus) — 2026-11-29

## Ask
Touch up front-facing menus before Settings:
- Reading Mode → modal with article text only + zoom in/out
- Screenshot → modal: Full Screen | Current Area, then PDF/JPG/PNG, with Back

## Done
- **Reading Mode** (`features/reader.rs`): extracts via existing pagejs reader, reloads the live page, presents `adw::Dialog` with article HTML in a WebView, zoom − / % / + (0.7–2.5). Ctrl+Alt+R toggles (closes if open).
- **Screenshot** (`features/asx_screenshot.rs`): `adw::Dialog` stack — step 1 region (Full Screen / Current Area), step 2 format (PNG/JPG/PDF) + **Back** + Capture → file save. Replaces single GtkPopover.

## Files
- `crates/copper-app/src/features/reader.rs`
- `crates/copper-app/src/features/asx_screenshot.rs`
- Installed `~/.local/bin/asx-satellite`

## Next (front menus lane)
- More page/tab context polish as needed; Settings still deferred.
