# Save for Later opens Reading List panel (2026-11-30)

## Ask
Clicking Save for Later did nothing visible. Should pop up the list. If the URL
is already saved, just open the window — no duplicates.

## Cause
`win.save-for-later` only upserted + toasted. No panel open. Duplicate URLs were
already upserted in place (no second row), but there was still no popup.

## Fix
- New URL → upsert, toast, `panels::show("reading-list")`, extract sidecar
- Already on list (`url_key` match) → `panels::show` only (no upsert / stats / extract)
- Tooltip: “bookmark this page and open the Reading List”

## Install
`copper-app` **0.7.7** → `~/.local/bin/asx-satellite` — **Restart**.
