# Summarize SHIPPED (0.7.5) — extractive, fread-aligned

## Product lock
Browser **Summarize** = UI for `fread --summary`. No LLM. No network (single-page).
Format verbatim: `Source-grounded extractive summary…` + passages + `Top terms:`.

## Shipped
- `features/asx_summarize.rs` — pure `summarize_text` / `summarize_blocks` + panel
- Extract via article-ish DOM JSON (heading / li cues)
- FEATURE_SUMMARIZE default ON
- Summarize Site… greyed (parked)

## Parked
- Site-level sitemap summarize
- Layer 3 structural / booknlp (belongs in findex)
