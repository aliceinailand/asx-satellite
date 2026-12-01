# ASX Satellite — Open Session + Startup Hibernation ship (2026-11-28)

## Shipped
- **Open Session** strip/topbar control (`document-open-symbolic` MenuButton popover) + palette `Open Session…` / `Ctrl+Shift+O`.
  - Per row: **New Window** (default, double-click), **Open Here** (confirm replace), **Append**.
  - Lists `autosave/default.json` + `sessions/*.json`; “Open file…” for arbitrary JSON.
- **`--asx-session=PATH|slug`**: child process restores into a new container; background tabs hibernate when Startup Hibernation is on.
- **Sleeping restore**: `load_session` / crash restore open via `with_browser` + `set_sleeping` before flush so inactive tabs never get a WebView.
- **Debounced autosave**: 2s → `~/.config/asx-satellite/autosave/default.json` (kept on clean quit). Crash file stays `autosave/working-session.json`.
- **Settings**: FEATURE_HIBERNATION retitled **Startup Hibernation** (default ON = hibernate background on restore; OFF = wake all). Tabs › idle sleep subtitle notes throttle/RAM.
- **Visual**: existing `.sleeping` dimming; tooltip **Hibernated — click to wake**.
- **Lazy-load**: `TODO(asx): lazy-load UserScript` stub in `features::page_created` only.

## Install
`~/.local/bin/asx-satellite` (release).

## Tests
- `copper-shell-core` `options::tests::parses_flags_and_addresses` (includes `--asx-session`)
- `copper-app` `asx_sessions::store::tests::{load_any_named_and_working, slugify_basic}`
- Fixed pre-existing zoom event_handler test `&mut ZoomManager`

## Deferred
- Lazy-load UserScript injection
- Hibernation **reap** mode Settings path (v1 = throttle / Copper sleep)
- Launch auto-restore from `default.json` when Copper `session.json` is empty (coordinate carefully)
