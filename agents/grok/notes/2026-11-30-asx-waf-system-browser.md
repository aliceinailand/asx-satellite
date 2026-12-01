# WAF block → Open in System Browser (2026-11-30)

## Diagnosis (accepted)
GoDaddy / Akamai Bot Manager (and similar Cloudflare Enterprise) fingerprint WebKitGTK via UA + TLS JA3/JA4 + JS sensors. Spoofing Chrome UA on WebKit makes it worse. Satellite cannot fully pass these WAFs inside WebKitGTK.

## Done
### Native WebView UA
- `copper-engine-webkitgtk` leaves User-Agent **unset** unless `PageOptions.user_agent` is set (default `None`). Comment documents why. ASX/`Copper` UA strings stay on Satellite's own HTTP clients only.

### Detect + escape hatch (`features/asx_waf.rs`)
- On **load finished**: evaluate challenge markers (Just a moment / Access Denied / “browser is a bit unusual” / Akamai+CF DOM hooks).
- On **detect**: stderr log `WAF block detected: {domain}`; toast with **Open in {default browser}**; dismiss leaves the challenge page alone.
- Cache domain in `~/.local/share/asx-satellite/waf-blocked.json` (MRU, max 100).
- On **navigate committed** to a known domain: offer the toast immediately (no wait for challenge HTML).
- Always available: Tools menu + palette **Open in System Browser** (`win.open-system-browser`, **Ctrl+Alt+O**) via `gtk::UriLauncher` (desktop default). Choosing it also remembers the domain.

## Install
`~/.local/bin/asx-satellite` — **Restart**.

## Honest boundary
Satellite = offline research + deterministic tooling. Aggressive bot WAFs are the class where non-Chromium engines lose; system-browser fallback is the product answer (same pattern as VS Code simple browser / OAuth shell-outs).
