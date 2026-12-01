# ASX Satellite: research tool, deterministic first (2026-11-28)

## Framing
- Product: **research tool** (tab sessions, search across tabs, export, notes, activity, site thresholds).
- Browser engine: **Rust** (Copper + WebKitGTK).
- Wider ASX suite: **Python** (bridge, crawlers, ftools, etc.) stays outside the chrome binary.
- Order: ship **deterministic** local behavior first; **LLM reasoning later** (Summarize / Leo-class).

## Consequences
- Core chrome paths must not require a model to work.
- FEATURE_SUMMARIZE default OFF until an LLM layer is intentionally added.
- Activity / Alerts / Blocks use local clocks + JSON thresholds only.
- Search All Tabs uses page.eval + title/URL match on device.
