# Splash + Restart setsid + new-container colours — 2026-11-28

## Restart relaunch
- Bug: detached `sh` waiter died with parent (SIGHUP) → Restart looked like Quit.
- Fix: `setsid sh -c '…wait for PID…; exec …'` (+ nohup fallback), log `/tmp/asx-restart.log`.
- Prefer `~/bin/asx-browser` when present so COPPER_WORLD/addons return on cold start.
- Unit: `restart_command_waits_for_old_pid_then_execs`.

## New container colours
- Bug: `SpaceColour::unused` walked `ALL` (Copper first) while Home counted as Indigo → first new container got Amber/Copper.
- Fix: `NEW_CONTAINER_ORDER` (Indigo → Lilac/Orange → … → Copper last); `unused` uses that order.
- Unit: `named_colours` asserts Home→Indigo, next→Orange(Lilac), not Copper.

## Splash (Three.js)
- Assets: `share/asx-satellite/splash/` (+ `~/.local/share/asx-satellite/splash/`).
  - `index.html` — 5s orbit → flyover → scorpion morph → "Alison Scorpion Satellite" blast.
  - `lib/three.min.js` — Three.js r128 UMD (offline).
  - `assets/scorpion*.png` — billboard texture (primitives fallback).
- Rust: `features/asx_splash` — undecorated 800×600 WebKitWebView, ephemeral session, 5s timeout destroy.
- Wired on cold `activate` only; skip with `ASX_NO_SPLASH=1` or missing HTML.
- Installed `~/.local/bin/asx-satellite`.

## Splash fix (raw HTML/JS text)
- Bug: `file://` `load_uri` showed raw source; main also covered the splash.
- Fix: `WebView::load_html` (forced `text/html`) with Three.js + scorpion PNG inlined;
  `enable_webgl`; main hidden during splash (re-hide ticks vs async `present()` race);
  splash modal + `transient_for` main; reveal main after 5s.
- Probe snapshot `/tmp/asx-splash-probe.png` @ ~3.8s: Earth + scorpion + title.
- Live check: wmctrl title `ASX Satellite` during splash → page title after ~5s.

## Tabs position menu
- Labels: **Tabs on Left** / **Tabs on Top** / **Tabs on Right** (no "the").
- `TabsPosition::Right` + `tabs.position` setting; column after page stack.
- Settings Appearance/Tabs segmented control includes Right.
- Ctrl+Shift+S cycles Left → Top → Right → Left.

## Splash still fallback
- Asset: `splash/assets/launch-still.png` (+ `.jpg`) — Earth + purple scorpion +
  “Alison Scorpion Satellite” (brand-inspired from alisonscorpionpublic).
- No WebGL / Three fail → HTML `still-mode` shows the still.
- Settings › General › **Launch animation** (`splash.animation`, default on).
  Off → GTK `Picture` still, ~1.5 s dwell. Env: `ASX_SPLASH_STILL=1`.
