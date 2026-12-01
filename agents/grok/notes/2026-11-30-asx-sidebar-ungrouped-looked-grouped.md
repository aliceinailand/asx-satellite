# Sidebar ungrouped tabs looked grouped (2026-11-30)

## Ask
Left sidebar: every tab looked nested/grouped (purple rail / Cosmic fill) whether
or not it belonged to a group.

## Cause
`FolderRow::Tab` covers both ungrouped tabs and non-leader group members.
`column.rs` always added `group-child` (+ later `in-group`) on that arm, so
plain tabs got group chrome.

Top-bar path was already gated (`if let Some(gid) = t.group`).

## Fix
Gate nest chrome on `t.group.is_some()`:

- member → `group-child` + `in-group` + `GROUP_CHILD_INSET` nest
- ungrouped → depth-only margin, no group classes

## Install
`copper-app` **0.7.6** → `~/.local/bin/asx-satellite` — **Restart**.
Ungrouped flush; grouped children nested with purple rail.
