# ASX splash — real progress, no “Ready” (2026-12-01)

## Ask
Intro said “Ready” while nothing meaningful was loading. Progress bar should track real load work during splash.

## Done
- Removed stage labels (`Initializing…` / `Restoring session…` / `Loading tabs…` / `Warming cache…` / `Securing connection…` / `Ready` / `Launching`).
- Splash HTML: purple bar only + `role="progressbar"`; `__asxSetProgress(pct)`.
- `shell::build_with_progress` reports phases: 8 → 28 (engine) → 48 (UI) → 58 (core) → 72 (lanes) → 88 (`start`).
- Activate: splash up → build_with_progress → DNS warm for open tab hosts → 92 → hold_then_reveal creeps 94→100 over dwell.
- `update_progress` flushes the GTK main loop so the bar paints between sync steps.
- Face **0.8.2**. Installed `~/.local/bin/asx-satellite` + synced `~/.local/share/asx-satellite/splash/index.html`.

## Files
- `crates/copper-app/src/shell.rs`
- `crates/copper-app/src/app.rs`
- `crates/copper-app/src/features/asx_splash/mod.rs`
- `share/asx-satellite/splash/index.html`
- `crates/copper-app/changelogs/0.8.2.md`

## Next
- **Restart** Satellite to load 0.8.2.
- Optional later: wire live WARP connect / active-tab Loaded into the last 6% instead of dwell creep.
