# ASX splash — always center + progress + parallel init (2026-11-28)

## Ask
Splash logo always monitor-center (ignore saved main-window pos). Splash = parallel init window with progress milestones. Active-tab load / ghost pills.

## Done
- **Center:** Removed `set_transient_for(main)` (that parked splash on restored main geom). Exact-title `ASX Satellite` + `wmctrl`/`xdotool`; `schedule_center_loop` for whole dwell. Live geom **560,240** 800×600 on 1920×1080 for entire dwell while main was at **640,228**.
- **Progress:** HTML `#progress-container` (purple `#7C3AED`→`#A78BFA` 3px bar + dim label). `window.__asxSetProgress(pct,label)`. Rust `update_progress` via `evaluate_javascript`. Milestones in `activate` (5/15/40/60/80) + hold_then_reveal (95/100).
- **Parallel init:** Already `show_splash` → `shell::build` (unmapped) → `hold_then_reveal`; hard cap const `HARD_CAP_MS=15_000`; min dwell 5s animated / 1.5s still.
- **Shell / active-only:** Startup Hibernation (`features.hibernation`) already opens background tabs **sleeping = no WebView** (ghost pills). Session load + crash restore use it. Adjacent / All / first-N Settings UI deferred (menus-before-Settings lock).

## Evidence
- `/tmp/asx-splash-geom2.txt` — all samples `560 240 800 600`
- `/tmp/asx-splash-t4.png` / xwd — Cosmic corners RGB(10,8,9); progress purple ~(86,27,188) at y≈555; ivory title pixels
- Installed `~/.local/bin/asx-satellite` + `~/.local/share/asx-satellite/splash/index.html`

## Files
- `crates/copper-app/src/features/asx_splash/mod.rs`
- `crates/copper-app/src/app.rs`
- `share/asx-satellite/splash/index.html` (+ installed copy)

## Next (optional)
- Settings › Sessions › On restore load: Active / Adjacent / All / first N (when Settings menu lane opens)
- Wire real WARP connect progress (async) instead of static 80% tick
- Hard-cap wait when init >5s (extend dwell until ready, ≤15s)
