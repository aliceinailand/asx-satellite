# Reading List UI — titles + Open/Read/Delete (2026-11-30)

## Ask
Reading List must not feel like a textarea. Show a **list of titles**; hover → URL; double-click → open tab; icon actions **Open | Read | Delete**. Read opens Reading Mode (distraction-free HTML over a dimmed/blurred tab). Prefer skipping a live page load when possible.

## Answer on “does Read skip loading?”
**Yes, when article HTML was cached at Save for Later** (page was open and extract succeeded). Read then opens the Reading Mode modal from cache with zero network.  
**If no cache yet**, Read opens the URL once, extracts, presents Reading Mode, and stores the HTML for the next Read.

## Done
### Panel rows
- Title only (no domain subtitle)
- Tooltip = full URL
- Double-click → open in a new tab
- Icons: `document-open-symbolic` (Open) · `view-reader-symbolic` (Read) · `user-trash-symbolic` (Delete)

### Article cache
- `Entry.article_html` (serde default empty; soft-cap 1.5 MB)
- Save for Later: upsert bookmark, then async extract `#office-reader` HTML, restore live tab, cache on the entry
- Read: cache hit → `reader::present_html`; miss → `reader::open_url_then_read` then cache

### Reading Mode
- Existing `adw::Dialog` modal with article HTML + zoom (tab behind stays dimmed/distraction-free)
- New helpers: `extract_article_html`, `present_html`, `open_url_then_read`

## Install
`~/.local/bin/asx-satellite` — **Restart**.

## Superseded
**2026-11-30 cache-on-save (0.7.1):** inline `article_html` + `reader::present_html` replaced by
sidecar files + dedicated Read modal. See `2026-11-30-asx-reading-list-cache-on-save.md`.

## Still parked
Full Save for Offline / `asx-offline://` page copies — see offline park note.
