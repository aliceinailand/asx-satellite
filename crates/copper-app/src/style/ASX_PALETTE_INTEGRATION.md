# ASX Palette — Style Guide v2

Loaded at GTK startup via `crate::style::load_asx_palette()` from `app.rs`.

## Tokens (mirror style-guide.html)

| Role | Cosmic | Light | White (`.asx-edition-white`) |
|------|--------|-------|------------------------------|
| Canvas | `#0A0809` | `#F7F4FC` | `#FFFFFF` |
| Panel | `#13111A` | `#FFFFFF` | `#FFFFFF` |
| Brand | `#A78BFA` | `#6D28D9` | `#6D28D9` |
| Action | `#7C3AED` | `#6D28D9` | `#5B21B6` |
| Action text | `#F5EDD8` | `#F5EDD8` | `#FFFFFF` |
| Gold / weight | `#C8A35A` | `#A8863F` | `#A8925C` |
| Data | `#22D3EE` | `#0E7490` | `#0E7490` |

Neutrals also drive `Palette::new` in `copper-shell-core` (tinted chrome CSS).
Gold is metadata/warnings only. No orange brand/action.
