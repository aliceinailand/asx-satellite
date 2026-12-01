# 2026-11-30 — Stats memory/RDAP + chrome + links + privacy + Download All

## Shipped (0.8.1)

### Stats (`asx_session_stats.rs` + `asx_domain_info.rs`)
- TabStats: runtime `web_process_pid` / `memory_kb` (serde skip); persisted `page_metrics`.
- DomainStats: RDAP fields + `last_rdap_at` + sitemap.
- PID set-diff on `page_created` (+750ms retry); VmRSS from `/proc/{pid}/status`.
- Page metrics JS on `LoadState::Finished`; sitemap HEAD if no `<link rel=sitemap>` (+ wp-sitemap for WP heuristic).
- RDAP via reqwest + IANA bootstrap; 24h TTL; SWR.
- Info UI: memory line, metrics under tab rows, registrar/year/age on domains; 5s memory poll while open.

### Chrome
- Top: tab tools (incl. Zoom In/Out, Read to Me). Foot: Container Note + Search.
- Incognito tooltip/toasts: short **Incognito** (no em-dash meta).
- `asx_tts.rs`: espeak-ng, Ctrl+Alt+S.

### Links / privacy / download-all
- `asx_links.rs`: Extract Links modal; View Sitemap when known.
- `asx_privacy_net.rs` + Settings › Privacy group; gates RDAP/sitemap.
- Download All Tabs: HTML export of already-loaded tabs; confirm >20.

### Parked
- Offline SWR + version history/diff until Save-for-Offline unparks.
- Full a11y CSS page; robots.txt fetch enforcement beyond stored toggle.

## Install
`~/.local/bin/asx-satellite` 0.8.1 — **Restart**.
