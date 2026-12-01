# ASX splash intro — center-first + longer title (2026-11-29)

## Ask
White form glimpsed off-center then jumped; intro must begin centered. Confirm full ~5s; if short, hold “Alison Scorpion” a bit longer.

## Done
- **Center-first:** `present_centered` — opacity 0 → present → center loop (wmctrl) → opacity 1. Cosmic `#0A0809` CSS under WebKit. `hold_then_reveal` re-centers only (no re-present from WM corner).
- **Dwell:** `SPLASH_MS = 5600` (was 5000). Title blast 3.5s → hold through **5.5s** (was hold end 5.0).
- HTML: `share/asx-satellite/splash/index.html` + `~/.local/share/asx-satellite/splash/index.html`
- Binary: `cargo build --release -p copper-app` → `~/.local/bin/asx-satellite`

## Verify
Restart Satellite once. First visible frame should be mid-screen; title should linger ~2s after blast.
