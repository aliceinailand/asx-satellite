# Container autosave — drop Open/Save strip icons (2026-11-30)

## Ask
Remove the Open Container and Save Container strip icons. Every container autosaves its own Form (properties + tabs). New containers autosave immediately. Exit flushes all containers. No manual Save required.

## Done
### Strip chrome
- Removed `document-open` (Open Container) and `document-save` (Save Container) from topbar and workspace strip.
- Strip now starts at Establish Group → Ungroup → Notes → Search → Container Note → Save for Later → Incognito.

### Silent per-container persistence
- Each open Space writes `~/.config/asx-satellite/sessions/{space-id}.json` (UUID slug, Form + tabs; empty Forms allowed).
- Hooked into `write_default_now` / `mark_clean_shutdown` via `asx_safety::set_extra_flush` so debounced tab/space changes and quit/close both flush.
- Startup `autosave_all` seeds disk for every already-open container.
- Discarding a container deletes its autosave file (`delete_autosaved`).

### Still available without strip icons
- Palette / Ctrl+Shift+O → Open Container picker.
- Palette / Ctrl+Shift+S → “Save Containers Now” (silent flush + toast).
- WorkingSession crash path (`autosave/default.json`) unchanged.

## Install
`~/.local/bin/asx-satellite` — **Restart**.
