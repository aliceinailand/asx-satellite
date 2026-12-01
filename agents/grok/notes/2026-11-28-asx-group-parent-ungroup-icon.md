# Group parent mark + Ungroup icon — 2026-11-28

- **Ungroup All** menu item: `gio::MenuItem` + `list-remove-all-symbolic` via `tabs::ungroup_all_menu_item`.
- **Group parent** tab chrome: `view-list-symbolic` badge (`.group-parent-mark`) on column leader + topbar leader, in addition to collapse chevron / `.group-leader` inset.
- Unit tests: `window::tabs::tests::{ungroup_menu_item_sets_symbolic_icon, group_role_classes_leader_only_gets_parent_chrome, group_parent_mark_is_not_the_collapse_chevron}`.
- Installed `~/.local/bin/asx-satellite`.
