# VPN ▸ three providers (2026-11-30)

## Ask
Container menu VPN should offer either/or choices; add third custom **GuardWire**; VPN ▸ 3 opts.

## Done
- Container chip menu **Privacy → VPN ▸**:
  1. Cloudflare WARP
  2. Proton VPN
  3. GuardWire (custom)
- Pick sets `vpn.provider` and enables VPN for that container; pick same again → off.
- **GuardWire**: SOCKS URI `vpn.custom_proxy` (default `socks5://127.0.0.1:1080`); must be listening.
- Edit Container: provider ComboRow + VPN switch.
- Settings → Privacy: provider ComboRow + GuardWire SOCKS URI (apply button).
- Feature label: VPN (WARP / Proton / GuardWire).

## Follow-up — provider badge
- Selecting a provider shows a small purple foot badge: **WARP** / **Proton** / **GuardWire**
- Container name suffix uses the same short label (not always “WARP”)
- Scorpion purple ring + tooltip includes provider; UI refresh on VPN pick

## Follow-up — popups
- **GuardWire** → SOCKS URI popup (Connect / Cancel)
- **Proton** → whole-device confirm (or missing-app → Privacy Settings)
- **WARP / backend fail** → error popup with Privacy Settings or Edit SOCKS URI

## Follow-up — four opts
- Container **VPN ▸**: **Off** · Cloudflare WARP · Proton VPN · GuardWire (custom)
- Menu title shows `VPN · Off` or `VPN · WARP|Proton|GuardWire`

## Install
`~/.local/bin/asx-satellite` — **Restart**.
