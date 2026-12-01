# Spell Check SHIPPED · Grammar PARKED (2026-11-30)

## Spell check (shipped — 0.7.4)
WebKitGTK built-in spellcheck via enchant/hunspell. Offline. No new crate.

- `copper_engine_webkitgtk::set_spell_checking(bool)` + `spell_dictionary_available()`
- Hardcoded `en_US` (multi-language later with multi-user profiles)
- Settings › General › **Spell Check** (key `autocorrect`, Satellite default ON)
- Applied at `settings::register`; toggle live (no restart)
- One-time toast when on but no en_US dict (`spell_check.dict_toast_shown`)
- `.desktop` `Recommends=hunspell-en-us;`

## Grammar check (parked)
Not in WebKitGTK. LanguageTool/Grammarly/local LLMs break the small-binary /
offline promise. Users drafting filings use LibreOffice. Do not implement.

## Add to Dictionary / Ignore (built-in — no code)
WebKitGTK + enchant already offer right-click **Add to Dictionary** / **Ignore**
on misspelled words in form fields. We do **not** reimplement that.

- Our page context-menu hook only strips stock Download* items and reorders
  Inspect / View Source; it leaves spellcheck stock items alone (`connect_context_menu`
  returns `false`).
- Spellcheck is on the **default** `WebContext` (process-wide) — not tied to
  per-container `NetworkSession` website-data dirs.
- Personal wordlist (writable): `~/.config/enchant/en_US.dic` (+ `en_US.exc`).
  System hunspell: `/usr/share/hunspell/en_US.dic` (read-only).
- Empty personal `.dic` is normal until the user adds words; file is user-writable.

**Manual check after Restart:** open a page with a text field → type `Seay` or
`VEHA` → red squiggle → right-click → expect Add to Dictionary / Ignore.
