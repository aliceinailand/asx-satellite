# Reading List per container (2026-11-30)

## Lock
Each container has its own unique metadata. Tabs in Container A are separate from
Container B. Save for Later / Reading List for the same URL in two containers =
two separate list entries.

## Was
Global `~/.local/share/asx-satellite/reading-list.json` — one list for the whole
app. Same URL could not be “new” in a second container.

## Now (0.7.8)
- Store: `reading-list/{safe_container_id}.json`
- Sidecars: still `reading-list/{sha256(url)[:16]}.article.html` (shared extract)
- `already_saved` / upsert / remove / export / clear scoped to active container
- Panel refreshes on container switch (`on_space_changed` from `Ui::refresh`)
- Legacy global file → first container that loads the list, then
  `reading-list.json.migrated`

## Still URL-global (parked)
Per-URL **tab Notes** (`notes.json`) remain keyed by URL only — not container.
Container Note is already per-space. Revisit tab-notes scoping if Alice wants
the same uniqueness rule there.

## Install
`copper-app` **0.7.8** → `~/.local/bin/asx-satellite` — **Restart**.
Create a second container, Save for Later the same URL, confirm two independent
lists.
