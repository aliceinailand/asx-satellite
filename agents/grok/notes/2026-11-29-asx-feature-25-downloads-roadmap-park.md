# Feature 25 + 25b Downloads — PARKED (2026-11-29)

**Status:** **SUPERSEDED 2026-11-29** — Alice unparked; see `2026-11-29-asx-feature-25-downloads-ship.md`. This file kept as the original design text.

## Feature 25: Downloads (Save TO + Ask Every Time)

### Settings (Settings → General → Downloads)
- `downloads.default_dir`: PathBuf — default `~/Downloads` (Linux/macOS), `%USERPROFILE%\Downloads` (Windows)
- `downloads.ask_every_time`: bool — **default true**

UI:
```
Default download folder: [~/Downloads] [Browse…]
[✓] Ask me where to save each file
```

### Behavior
| Mode | Flow |
|------|------|
| `ask_every_time == true` | Trigger → `GtkFileChooserNative` (default dir + suggested name) → Save / Cancel (toast “Download cancelled.”) |
| `ask_every_time == false` | Silent to `default_dir/{filename}`; dedup ` (1)`, ` (2)`; toast 5 s: Saved + [Open] [Show in folder] [×] |

**Save Link/Image As…** (right-click): **always** shows chooser, ignoring `ask_every_time`.

### State
```rust
struct ActiveDownload {
    id: u64,
    url: String,
    filename: String,
    dest_path: PathBuf,
    total_bytes: Option<u64>,
    received_bytes: u64,
    status: DownloadStatus, // InProgress | Paused | Done | Error | Cancelled
}
```

### UI: Download shelf (window bottom)
- Shows while active or recently completed
- Row: name, progress (if total known), speed, [Cancel]
- Done: checkmark, [Open] [Show] [×]
- Auto-hide 5 s after last complete (or [×])
- Shelf header → session Downloads popover (this session only)

### Engine hook (Linux now)
WebKitGTK 6 `WebKitDownload` on context (attachment / non-renderable MIME). Connect progress/finished for shelf. SoupSession already in stack.

### Platform trait (when cross-platform seed lands)
- `show_save_dialog(title, default_dir, default_name) -> Option<PathBuf>`
- `open_file(path)`
- `reveal_in_file_manager(path)`
- `default_download_dir() -> PathBuf`

### Settings JSON
```json
{ "downloads": { "default_dir": "~/Downloads", "ask_every_time": true } }
```

### Do NOT (25)
- No dedicated download-manager page (shelf + session history enough)
- No resume-interrupted in v1 of 25 alone (see 25b for auto-retry/Range)
- No per-site download block here (Blocks feature)
- No download queue / concurrency limit (all run concurrent)
- No post-download “move to folder” UI

---

## Feature 25b: Download Retry (Auto, 3 Attempts)

Hardcoded **3** retries. No user knob. No concurrent limit.

### On failure (network / 5xx / timeout / reset)
1. `attempt += 1`
2. If `attempt <= 3`: status Retrying; shelf “Retrying (n of 3)…”; wait **2 / 4 / 8 s** (`2^attempt` with attempt 1→2s)
3. If `supports_range` (from first response `Accept-Ranges: bytes`) and `received_bytes > 0`: `Range: bytes={received}-`, append; else delete partial, restart from 0
4. If server returns **200** to a Range request: treat as ignore-Range → delete partial, restart
5. If `attempt > 3`: Failed — shelf red ✗ “Failed after 3 attempts. [Retry] [Discard]”
   - [Retry] resets counter, tries again
   - [Discard] removes partial, clears row

### Extra fields
- `supports_range: bool`
- `attempt: u8` (0–3)

### Do NOT retry
- User [Cancel]
- 4xx (404/403)
- Browser close (partial may remain on disk; user re-downloads manually)

### Do NOT (25b)
- No concurrent limit
- No configurable retry count (optional future: `downloads.max_retries` default 3)
- No “retry all failed”
- No scheduled retry window
- No background download after browser quit (system service, not browser)

---

## Sequencing
1. Linux WebKitDownload + settings + shelf + ask/silent + Save As always-chooser
2. 25b retry/Range on same `ActiveDownload`
3. Platform trait methods when cross-platform park reopens

## Explicit do-not now
Do not wire Settings → Downloads, shelf, or WebKitDownload handlers until Alice unparks this feature.
