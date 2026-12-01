# ASX splash — center, satellite craft, cover, style-guide colors (2026-11-28)

## Ask
Splash starts centered; actual satellite-looking figure; scorpion grows to cover Earth; “Alison Scorpion Satellite” matches ASX style-guide Cosmic tokens.

## Done
- **Center:** `center_on_screen` via Gdk monitor geom + `wmctrl -i -e`; retries at 50/120/250 ms. Live settle **560,240** for 800×600 on 1920×1080 (exact mid).
- **Satellite craft:** LEO silhouette — ivory bus `#E8E6F0`, deep-purple panels `#7C3AED`, teal cells `#22D3EE`, champagne dish `#C8A35A`. MeshBasicMaterial, billboarded, hold ~0.6 s on the right of Earth then orbit. `SAT_SCALE=2.6`, `ORBIT_R=2.05` (fits frame; no edge clip).
- **Scorpion cover:** `SCORPION_BASE=2.4`, `SCORPION_COVER=1.35` — mark blankets the Earth disc before title blast.
- **Title colors (style guide v2 Cosmic):** canvas `#0A0809`, action type ivory `#F5EDD8`, Universe purple `#A78BFA` + deep purple `#7C3AED` glow. Label: **Alison Scorpion Satellite**.

## Evidence
- `/tmp/asx-splash-sat8.png` (+ crop `/tmp/asx-splash-sat8-crop-pop.png`): craft right of Earth (gold dish, teal/purple wings, ivory bus).
- `/tmp/asx-splash-cover8.png`: scorpion over Earth + ivory title with purple glow.
- wmctrl geom settle: `560 240 800 600`.

## Paths
- Installed: `~/.local/share/asx-satellite/splash/index.html`
- Source: `share/asx-satellite/splash/index.html` in copper-linux-asx-fork-prep
- Probe helper: `?freeze=N` holds timeline at second N (QA).

## Note
Initial map may flash at 1120,448 for &lt;250 ms before recenter retries land on 560,240.
