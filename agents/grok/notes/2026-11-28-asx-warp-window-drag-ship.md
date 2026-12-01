# ASX WARP + window-drag ship — 2026-11-28

## Done
- **Window drag expanded:** column tab-list + foot wrapped in `GtkWindowHandle` (empty gaps drag); Cosmic newtab posts `asxWindowDrag` → `gdk_toplevel_begin_move` on mousedown in whitespace.
- **Cloudflare WARP** installed (`cloudflare-warp` 2026.8.2115.0) in **proxy mode** on `127.0.0.1:40000` (`warp=on` verified via curl trace). Forced configure with `--force-depends` (gnupg2/libnss3-tools soft; gnupg + libnss3 already present). apt mirror sync was broken that hour.
- **`features/asx_warp.rs`:** `Space.vpn_enabled`, Edit Container switch, Ctrl+Alt+V / palette toggle, SOCKS5 on that container's `NetworkSession`, auto own-cookies profile when enabling, scorpion purple ring + tooltip `🔒 WARP`, foot label `· WARP`. Disconnects warp-cli when no container still needs it.
- Feature gate `features.warp` (default ON). Installed `~/.local/bin/asx-satellite` + `copper`.

## Toggle paths
1. Edit Container → Privacy → WARP VPN
2. Ctrl+Alt+V / palette “Toggle WARP VPN for This Container”

## Notes
- Per-container proxy shares a NetworkSession with the space profile; enabling VPN forces an own cookie jar so the default profile is not proxied for other containers.
- Fork prefers-color-scheme patch still deferred (Option B Dark Reader already shipped).
- uBlock still later.

## Follow-up: free provider choice + prime-menu toggle

- Providers: **Cloudflare WARP (free)** (default, per-container SOCKS5) or **Proton VPN (free)** (whole-device; opens `protonvpn-app`). Setting `vpn.provider`. Only one at a time.
- Prime (hamburger) menu bottom section **VPN**: checkbox `VPN` (`win.vpn`) + submenu **VPN provider**.
- Same toggle: Ctrl+Alt+V, Edit Container → VPN, palette.
