# Local Session Stats / Info panel SHIPPED (2026-11-30)

## Naming lock
**Local session stats** — never “telemetry.” No network, no third-party, no opt-in.
UI: **Info** button (`info-symbolic` beside container header); export: **Export Stats**.
Palette command: **Container Info**.

## Storage
`~/.local/share/asx-satellite/stats/{container_id}.json`
In-memory cache + debounced save ≤1 / 5s. Flush on Info open, Export, and window close.
Skip Incognito / private tabs.

## Module
`crates/copper-app/src/features/asx_session_stats.rs`
Registered from `features/mod.rs`. Info button in `window/column.rs` `rebuild_space`.
Reading-list hook: `record_reading_list_add` after successful Save for Later upsert.
Downloads: `shell.downloads().subscribe` on `Finished` (engine events).

## Tracked
Container open duration · active/inactive tabs · dwell + avg · visit counts ·
recent URLs (20) · domain visits/downloads/exts · offline saves · reading-list adds ·
total loads / downloads / bytes · rough share-dir size row.

## UI
AdwDialog (~900×600): summary · tab table (grouped by domain) · domain table ·
Export Stats / Clear (confirm) / Close.

## Tests
`cargo test -p copper-app asx_session_stats --lib` — 3 unit tests green.

## Multi-user
**Parked** — see `2026-11-30-asx-multi-user-profiles-park.md`.

## Install
`~/.local/bin/asx-satellite` — **Restart** to load.
