# Reading List — cache on save / Read modal (2026-11-30)

## Ask
Option 1 only: cache article HTML when saving for later. Reject network-on-every-Read and
park-until-offline. Read must work offline from a small sidecar. Save for Offline stays the
heavy opt-in layer (still parked).

## Design
| Feature | Stores | Size | Network to open |
|---------|--------|------|-----------------|
| Save for Later (Read) | Article HTML fragment | ~5–50 KB | No (cached) |
| Save for Offline | Full page + assets | ~1–50 MB | No |
| Neither | URL + title | ~200 B | Yes |

## Done
### Store
- Path: `~/.local/share/asx-satellite/reading-list.json` + `reading-list/{hash16}.article.html`
- Hash: `sha256_hex(normalized_url)[:16]` via `copper_core::addons::bundle::sha256_hex`
- `Entry.article_cached`; legacy `article_html` migrates once then cleared (`skip_serializing`)
- Max fragment 500 KB (truncate to last `>`)

### Save for Later
- Upsert bookmark → toast “Saved to reading list.”
- If page loaded: `page.eval(EXTRACT_JS)` (clone then strip nav/aside/footer/…; non-destructive)
- Write sidecar → `article_cached: true`; empty/error → `false` (lazy on Read)

### Read modal (`adw::Dialog`)
- Header: title; body: stack loading / error / article WebView
- Article WebView: ephemeral session, JS off, no nav chrome; `load_html` + base URI
- Cache hit → instant; miss → hidden WebView load → extract → sidecar → show (10s timeout)
- Footer: Open Full Page · Save for Offline (parked toast) · Close
- Open Full Page: offline + `offline_saved` → `asx-offline://{host}{path}`; else new tab

### Surfaces
- Panel row Read (`view-reader-symbolic`); tab menu Save for Later + Read
- Palette: Save for Later / Reading List

## Install
`copper-app` **0.7.1** → `~/.local/bin/asx-satellite` — **Restart**.

## Follow-up 0.7.2 — datetime + treeview columns
- `saved_at` = ISO-8601 UTC; legacy bare unix migrated on load
- Panel header **Title | Saved**; rows sorted newest-first; Saved tooltip = ISO
- First-save time kept on re-upsert (not bumped)

## Still parked
Full Save for Offline / `asx-offline://` renderer — see offline park note.
