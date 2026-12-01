# Search All Tabs — overlay vs dialog (local privacy)

**Date:** 2026-11-28  
**Surface:** ASX Satellite `features.search_all_tabs` (`Ctrl+Shift+F`)  
**Code:** `crates/copper-app/src/features/asx_content/mod.rs`

## Rule of thumb (JP Casabianca / popover-vs-dialog)

| Pattern | Use when |
|---------|----------|
| **Overlay / side panel** | Contextual, dismissible, non-disruptive search (Spotlight-style) |
| **Dialog (`showModal` / `adw::Dialog`)** | Search must own focus; background must be suspended — especially when results include **sensitive URLs or page text** that background content must not observe |

## Aspect tradeoffs

| Aspect | Overlay (command palette / side panel) | Dialog (native modal) |
|--------|------------------------------------------|------------------------|
| Background state | Remains interactive (or dimmed) | **Inert** — unavailable to user & AT |
| Focus | Contextual; returns to invoker on close | Contained (focus trap); Tab cycles inside |
| Dismissal | Light (backdrop / Escape) | Explicit (button / Escape) |
| Disruption | Low | Higher |
| A11y risk | Focus management easy to get wrong | Native inert / focus-trap semantics |
| Privacy surface | Must guard framing / focus leakage | Inert background reduces side-channels |

## Local-privacy checklist (both patterns)

1. **No data leaves the device** — index/query in memory only; erase on close. Satellite: local `page.eval` + title/URL match; no server; Incognito/private skipped.
2. **Framing protection** — web overlays inside a page can be hijacked by a malicious site. Satellite panel is **chrome GTK**, not in-page DOM → not frameable by tab content. (Web extension overlays need token-gated origin checks; native chrome does not have that class of attack.)
3. **Focus leakage** — with a non-inert overlay, background page scripts can observe focus shifts and infer query activity. A modal makes the page inert and closes that channel.

## Satellite decision (current)

**Shipped:** History-style **side panel** (overlay family), not a blocking dialog.

Reasons already recorded in `2026-11-28-asx-phase1-3-polish.md`:

- Brave Tab Search / Tab Focus inspiration → panel over modal
- Low disruption for research workflow
- Local-only; Enter-to-search (async eval), not every keystroke
- Escape closes; chrome-owned UI (not in-page)

**Known tradeoff:** Results can include **page-text snippets** (body `textContent` via `page.eval`). Per the dialog rule of thumb, that sensitivity class prefers an inert modal. The panel keeps the WebKit view interactive while snippets are listed — a residual focus/side-channel surface relative to `showModal()`.

## When to promote to dialog (future, not this change)

Ship or offer a **modal dialog** path if any of these become product requirements:

- Snippets routinely show secrets / mail / banking page text
- Threat model includes hostile content scripts observing chrome focus while Search All Tabs is open
- Accessibility audit requires a true focus trap for this surface

Suggested shape: keep panel for **title/URL-only** quick find; open `adw::Dialog` (or modal) when a hit’s snippet came from **body text**. Do not move the feature into the page DOM.

## Non-goals here

- No cloud / Leo-class title upload
- No change to `FEATURE_SUMMARIZE` (stays off)
- No in-page overlay (would reintroduce framing risk)
