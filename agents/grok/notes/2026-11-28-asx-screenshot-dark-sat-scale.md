# Screenshot Feature 20 + Dark Mode labels + smaller sat (2026-11-28)

## Ask
- Splash satellite too large → shrink.
- "Dark Mode for this Site" → "Dark Mode"; when on → "Default Mode" (CSS invert still applied).
- Replace Full-Page Screenshot… with Feature 20 popover: Full Page / Visible × PNG / JPG / PDF.

## Done
- **SAT_SCALE** `2.6` → `1.55` in splash `index.html` (installed + share).
- **Dark Mode:** page context + tab menu labels via `menu_label_for_active` / `menu_label_for_tab`. Toast "Dark Mode" / "Default Mode".
- **Screenshot:** new `features/asx_screenshot.rs` — GtkPopover (region radios, format toggles, Capture). Snapshot FullDocument|Visible → encode PNG / JPEG (`jpeg-encoder`) / single-page PDF (JPEG XObject). Save dialog → ~/Pictures (else Downloads). Toast `Saved: {name} ({size})`. Hibernated → "Restore the tab first." Ctrl+Shift+P. Tab menu **Screenshot**. Settings keys: `screenshot.default_format|default_region|jpg_quality`; gate stays `features.full_page_shot` (+ alias `features.screenshot`).

## Evidence
- Unit: `jpeg_pdf_round_minimal` PASS
- Binary strings: `Default Mode`, `Dark Mode`, `Screenshot`, `Full Page`, `PNG`/`JPG`/`PDF` — no `Full-Page Screenshot…` / `Dark Mode for This Site`
- Splash craft pixels reduced vs prior scale; Cosmic corners still (10,8,9)

## Files
- `share/asx-satellite/splash/index.html`
- `crates/copper-app/src/features/asx_screenshot.rs` (new)
- `asx_dark_reader.rs`, `asx_content/mod.rs`, `features/mod.rs`, `window/tabs.rs`, `actions.rs`, `settings.rs` keys
- Installed `~/.local/bin/asx-satellite`
