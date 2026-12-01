# 2026-12-01 — Opt-in crash reports (0.8.3)

## Done
- Module: `crates/copper-app/src/features/asx_crash_report/{mod,scrub,store,submit,ui}.rs`
- Wired: `features::register` + `install_panic_hook()` in `lib.rs` before GTK
- Settings → Privacy → Crash reports (Ask/Always/Never) + Delete
- Settings key: `crash_reports.mode` in copper-core
- Issues dest: `aliceinailand/asx-satellite` (compile-time)
- Token path: `~/.config/asx-satellite/github-token` (not bundled)
- README trust line amended
- Unit tests: scrub, retention, dedup (4 pass)
- Face **0.8.3**

## Manual verify
1. Restart Satellite (load 0.8.3)
2. Settings → Privacy → see Crash reports combo
3. Optional: place GitHub App token at `~/.config/asx-satellite/github-token`
4. Panic/test: write a fake JSON under `~/.local/share/asx-satellite/crash-reports/` then relaunch → consent dialog

## Not done / out of scope
- Maintainer must create the GitHub App + place token (agent does not ship secrets)
- Labels `bug`/`crash`/`auto-reported` should exist on the repo (submit retries without labels on 422)
