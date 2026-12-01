# Visible rebrand + ASX-smol classify — 2026-11-28

## Binary
- `~/.local/bin/asx-satellite` (also `~/.local/bin/copper`) from `copper-linux-asx-fork-prep`
- `--version`: `Alison Scorpion Satellite 0.6.4`
- Launch: WM_CLASS `asx-satellite`; title `… — Alison Scorpion Satellite`
- Start Menu: `~/.local/share/applications/asx-browser.desktop` → `Exec=/home/alice/bin/asx-browser %U` (prefers `~/.local/bin/asx-satellite`)

## Branding
- About/Updates use `PRODUCT_NAME` + `https://alisonscorpion.com/` (no copper-browser release ping)
- User-Agent: `ASX/<ver> (Linux)`
- Palette: `asx-palette.css` via `load_asx_palette` (`#F7F4FC`/`#6D28D9` light; `#0A0809`/`#A78BFA` dark)

## New Container
- Foot `+` / `win.new-space` → `Space::new` sets `container_id`, `ledger_root`, `ops_ceiling=1000`
- Unit: `browser::tests::new_container_carries_asx_ledger_metadata`

## ASX-smol
- Bridge `:4124` `/agent/classify` + `/agent/smol`
- Agent sidebar Classify button → ASX-smol Ollama route
- Evidence: `/tmp/asx-rebrand-evidence/smol-classify.json` (`route=research`)
