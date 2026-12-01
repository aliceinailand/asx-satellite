# Ungroup All icon left of Search (2026-11-30)

## Ask
Icon menu: left of Search, add **Ungroup all**.

## Done
- Action `win.ungroup-all-active` dissolves every group that has member tabs (tabs stay open).
- Icon `list-remove-all-symbolic` (same as tab-menu Ungroup All).
- Strip order (locked): **Establish Group → Ungroup All → Notes → Search**
  - top bar (`window/topbar.rs`)
  - left workspace strip (`features/asx_workspace.rs`)
- Palette command **Ungroup All**.
- Toast: none / “Ungrouped N group(s)”.

## Follow-up 2026-11-30
- Removed Clear Container / start-fresh strip icon (`document-new-symbolic` / `win.new-session`) from top bar + workspace strip. Palette **Clear Container** kept.

## Install
`~/.local/bin/asx-satellite` — **Restart**.
