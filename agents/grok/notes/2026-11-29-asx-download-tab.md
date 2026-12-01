# Download Tab — SHIPPED (2026-11-29)

Replaced stock **"Download Linked File"** with **"Download Tab"** submenu.

## Options
HTML · MHTML · PDF · MD · TXT

## Surfaces
- **Page context menu:** always shows Download Tab (not link-only). Stock Download* removed. Save Image As… kept (chooser).
- **Tab strip menu:** "Export as" → "Download Tab" with all five formats.
- **Settings Features:** label "Download Tab" (`features.export_as`).

## Implementation
- `features/asx_content/mod.rs` — `ExportFmt::{Html,Mhtml,Pdf,Md,Txt}`; chooser-first; MHTML via `WebView::save_to_file(SaveMode::Mhtml)`; PDF via `PrintOperation` print-to-file.
- `features/mod.rs` — `ensure_download_tab_and_save_as` + `ContextMenuItem::with_submenu`.
- `window/tabs.rs` — submenu rename + MHTML/PDF.
- Installed: `~/.local/bin/asx-satellite`

## Parked
Features 21–24, cross-platform Platform/wry, range resume (25b).
