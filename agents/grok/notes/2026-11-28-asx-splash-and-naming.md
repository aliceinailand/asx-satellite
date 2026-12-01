# Splash screen + product naming — design lock

**Date:** 2026-11-28  
**Status:** Design only. No code yet.

## Naming

| Context | Name |
|---|---|
| Brand / identity | Alison Scorpion |
| Product (UI, splash, About) | **ASX Satellite** |
| Binary / CLI | `asx-satellite` |
| D-Bus | `com.alison.ASX` |
| Config | `~/.config/asx-satellite/` |
| About | “ASX Satellite by Alison Scorpion” |
| User-Agent (when set) | `ASX/1.0 (Linux; ASX Satellite)` |

### Metaphor: Container + Satellite (VB6 Form lineage)

- **Container** = named session / space (the Form): owns child tabs, own cookies/profile, unload closes the whole set. Matches shipped UI language (“New Container”, “Incognito Container”).
- **Satellite** = the relay that fetches and delivers into the container (`GET` → bytes → render). Not an explorer/crawler — a messenger on demand.
- Orbit language still works: launch session, warm/scan targets, deorbit (close). Sell **precision instrument** (scorpion + purple glass), not “passive dish / suburb.”

Full “Alison Scorpion Satellite” = company-product style; short face = **ASX Satellite**.

## Splash / intro (GTK4)

Goals: cover slow init (WebContext, session restore, DNS warm) with brand motion; DE startup notification only for the **real** window.

Sketch:

1. Splash `gtk::Window`: undecorated, `auto_startup_notification(false)`, Splashscreen type hint where available
2. Content: prefer **WebKitWebView** → `file://…/splash/index.html` (reuse site Three.js / CSS / scorpion) — same stack as Satellite
Alternates: GStreamer 1–2 s clip; Cairo DrawingArea; sprite sheet
3. `present()` + drain pending events so first frame paints
4. Run init (context, sessions, warm-up)
5. Minimum dwell **~1.5 s** so animation completes even if init is fast
6. Destroy splash; main window with startup notification re-enabled; optional cross-fade

Wayland: splash type hints are advisory; keep splash small and brief. Do not block forever if animation asset missing — fall back to static logo.

## Related

- Speculative warm-up: `2026-11-28-asx-speculative-warmup.md`
- Branding / palette already in tree; splash assets path TBD (`/usr/share/asx-satellite/splash/` or beside binary)
