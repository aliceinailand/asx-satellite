# View Source empty shell — 2026-11-28

When `document.documentElement.outerHTML` is empty or only
`<html><head></head><body></body></html>` (optional doctype / whitespace),
View Source shows: **"The page source could not be retrieved."** instead of
the blank shell. Helpers: `is_empty_source_document`, `view_source_display_body`
in `features/asx_content/mod.rs`. Installed `~/.local/bin/asx-satellite`.
