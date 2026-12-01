# Container Note + Save for Later (2026-11-30)

## Ask
- Note icon **right of Search** = metadata for the **entire container** (tab notes stay per-URL).
- Save for Later / Reading List = light URL bookmark (not Offline download). Offline remains design-parked; `offline_saved` probes future offline store path.

## Done
### Container Note
- Store: `~/.config/asx-satellite/container_notes.json` (keyed by space id)
- Action `win.container-note`; icon `x-office-document-symbolic` immediately **right of Search**
- Palette: **Container Note**

### Save for Later
- Store: `~/.local/share/asx-satellite/reading-list.json` (XDG_DATA_HOME)
- Upsert by normalized URL; soft-cap 10k
- Toolbar `bookmark-new-symbolic`; tab menu **Save for Later**; palette **Reading List** panel
- Panel: list / open / remove / Remove All
- Feature flag `features.reading_list` (default on)
- Offline compose: flag only until Save for Offline unparks

## Follow-up — Incognito eye
- Moved eye off column foot → top icon strip, **far right** of Search / Container Note / Save for Later.

## Install
`~/.local/bin/asx-satellite` — **Restart**.

## Still parked
Save for Offline (`asx-offline://`), Save All for Offline, History/Acquire — see `2026-11-29-asx-offline-history-acquire-design-park.md`.
