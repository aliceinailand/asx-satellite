# Container create/remove confirms + container-scoped reopen

**Date:** 2026-11-28

## Behaviour
- Foot chips `+` → confirm “Are you sure you want to create a new container?” → Create opens Edit Container.
- Trash (`user-trash-symbolic`) next to `+` → confirm “Are you sure you want to remove this container? This action cannot be undone.” → removes current container, its tabs, and that container’s closed-tab stack. Disabled when only one container remains.
- Same remove confirm from Edit Container / menu / palette **Remove Container…**.
- Reopen closed tab (foot undo, Ctrl+Shift+T, Ctrl+T Recently Closed) only restores tabs closed in the **current** container.

## Code
- `spaces/ui.rs` — `ask_create`, `create_space_now`, chips trash, simplified `ask_delete`
- `browser.rs` — `has_closed_in_space`, `reopen_closed_in_space(_at)`, purge closed on discard remove; unit `reopen_closed_is_container_specific`
- `shell/mod.rs` — `reopen_in_current_at`, drop pages on discard remove
- `column.rs` / `palette` / `actions` — sensitivity + Recently Closed filter

## Install
`~/.local/bin/asx-satellite` (+ `copper`). Quit and relaunch.
