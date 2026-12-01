# Container = VB6 Form (property bag) — design lock

**Date:** 2026-11-29  
**Alice:** A container holds all settings / properties / data / metadata for that workspace — think Visual Basic 6.0 containers (Forms). Not “a list of tabs.”

## Model
- **Container** ≡ VB6 **Form**: named surface with its own property bag.
- **Tabs** ≡ controls on the Form (children), not the unit of persistence or identity.
- Save / load / unload operate on the **Form** (whole container), including properties + child tabs.
- Satellite = the relay that fetches into the Form; it is not the Form.

## Already on `Space` (Form fields today)
| Field | Role |
|---|---|
| `id` / `container_id` | Identity |
| `name`, `hue`, `icon`, `theme` | Face / chrome |
| `profile` | Own cookies (cookie jar) |
| `incognito` | Privacy mode for all children |
| `vpn_enabled` | Per-container WARP/proxy |
| `ledger_root`, `ops_ceiling` | ASX ledger / ops metadata |
| `extra` | Extensible property bag (`serde` flatten) |
| Tabs in that space | Child controls (URLs, pins, groups) |

## Product consequences
- Named Save/Open = serialize/restore a **Form snapshot** (properties + tabs), not a free-floating “tab session.”
- Edit Container UI = property sheet for the Form.
- New Container = new Form; Clear Container = wipe children, keep Form identity/settings unless asked otherwise.
- Download Tab stays page export (one control’s content), orthogonal to Form save/load.

## Shipped 2026-11-29 — full Form Save/Load
- `NamedSession.form` (`ContainerForm`): hue, icon, profile, incognito, vpn, theme, ledger_root, ops_ceiling, extra.
- Save writes Form bag + tabs; empty tabs still allowed.
- Open **New Container** / **Replace** restore Form properties then tabs.
- **Append** merges tabs only (does not overwrite Form properties).
- Old JSON without `form` still loads (`#[serde(default)]`).

## Deferred
- Per-container settings that today live only globally.
- Disk folder rename `sessions/` → `containers/`.
