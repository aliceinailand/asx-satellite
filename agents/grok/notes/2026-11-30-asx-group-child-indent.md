# Group child nest visual (2026-11-30)

## Ask
Establish Group looks good on the leader, but 2nd/3rd tabs only change menu items —
need a visual that they sit *inside* the group (left sidebar).

## Cause
Leader prepends parent-mark (~14px) + chevron (~18px) before the favicon. Children
only got `depth * 16` ≈ 16px margin-start, so their titles sat *left* of the leader
title — nesting was invisible. Top-bar CSS also forced `margin-start: 0` on
`.tab-pill.group-child`, wiping Rust indent there.

## Fix
- `column.rs`: `GROUP_CHILD_INSET = 40` + deeper folder steps; add `in-group` class
- `asx-palette.css`: purple inset rail + Cosmic fill on `.copper-row.group-child`;
  drop `margin-start: 0` on tab-pill children
- `topbar.rs`: child margin 32px

## Install
`~/.local/bin/asx-satellite` 0.0.85 — **Restart**. Add a second tab to a group and
confirm it steps in under the leader with a purple left rail.
