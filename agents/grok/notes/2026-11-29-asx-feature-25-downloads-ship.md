# Feature 25 + 25b Downloads — SHIPPED (2026-11-29)

Alice unparked Downloads (cross-platform park stays parked). Built on Copper’s existing WebKitDownload + panel stack.

## Feature 25
- **Settings → General → Downloads**
  - Save to + **Browse…** (existing)
  - **Ask me where to save each file** switch (`downloads.ask`, **default true**)
- **Ask on:** `decide_destination` → `AwaitingDestination` → `GtkFileDialog` save → `set_download_destination` / cancel toast “Download cancelled.”
- **Ask off:** silent to folder with `(1)` `(2)` dedup (`unique_path`)
- **Save Link As… / Save Image As…** on page context menu: stock Download* removed; always force chooser via `force_ask_next_download` + `start_save_as`
- **Finished toast:** “Saved: {name}” + **Open** (5 s); panel Ctrl+Shift+Y still the full shelf/history
- Engine: `set_download_ask` / `force_ask_next_download` / `set_download_destination`; `Destination.supports_range` from `Accept-Ranges: bytes`

## Feature 25b
- Auto-retry up to **3** on fail (not cancel, not 4xx): backoff **2 / 4 / 8 s**
- Panel shows **Retrying (n of 3)…**; after 3: “Failed after 3 attempts” + **Retry** / **Discard**
- **Range resume:** WebKitDownload has no Range API — retries **restart from scratch** (partial removed). `supports_range` recorded for a later custom HTTP path.

## Install
`~/.local/bin/asx-satellite`

## Explicit still-parked
Cross-platform `Platform` trait / wry / macOS·Windows shells — not this ship.
