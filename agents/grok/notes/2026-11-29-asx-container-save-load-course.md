# Course lock — save/load Containers (not tab sessions)

**Date:** 2026-11-29  
**Alice:** “each container can be saved, not the tabs… loading containers or saving containers, not tab sessions.” Confirmed: **containers only**.

## Model
- **Unit of save/load = Container** (Copper `Space`) — VB6 **Form**: property bag + child tabs. See `2026-11-29-asx-container-as-vb6-form.md`.
- Tabs are controls on the Form; there is no separate “tab session” product.
- Named files under `~/.config/asx-satellite/sessions/*.json` are **saved containers** (path kept for compatibility; face language is Container).
- Crash/autosave `WorkingSession` (all open containers) stays engine recovery — not the named Save/Open product.

## Already true in code
- `store::from_shell` snapshots **current container** only.
- Open → New Container / Replace current / Append current.

## This pass
- Relabel UI: Save/Open/Clear **Container** (was Session / Tab Sessions).
- Settings feature: **Saved Containers**.
- **Download Tab** (HTML/MHTML/PDF/MD/TXT) stays a **page export** tool — orthogonal to container save/load.

## Parked
- Rename disk folder `sessions/` → `containers/` (dual-read).
- Per-container autosave files (beyond named Save).
