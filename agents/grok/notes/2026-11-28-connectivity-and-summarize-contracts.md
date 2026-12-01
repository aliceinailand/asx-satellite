# Connectivity indicator + Summarize contracts (ASX Satellite)

**Date:** 2026-11-28  
**Status:** Connectivity indicator **shipped** in `features/asx_connectivity` (policy + NM/HTTP/networkd I/O + chrome dots on topbar/column foot). `FEATURE_SUMMARIZE` remains **default off**.

---

## 1. Force NetworkManager connectivity re-check

### D-Bus

```
Method:  org.freedesktop.NetworkManager.CheckConnectivity()
Path:    /org/freedesktop/NetworkManager
Returns: u (NMConnectivityState)
```

| Value | Name | Indicator hint |
|------:|------|----------------|
| 0 | UNKNOWN | Green/hidden or “?” |
| 1 | NONE | Red offline |
| 2 | PORTAL | Orange captive portal |
| 3 | LIMITED | Orange limited |
| 4 | FULL | Green / hidden |

### When to call `CheckConnectivity()` in ASX

| Trigger | Why |
|---------|-----|
| User clicks orange **portal** dot | Just finished captive-portal login — confirm through |
| User clicks red **offline** dot | Just reconnected Wi‑Fi — don’t wait for ambient timer |
| Tab navigation fails with a **network error** | Update icon immediately |
| **Do not** call on every tab load | Ambient 300 s NM timer is enough |

CLI smoke: `nmcli network connectivity check` → `full` | `portal` | `limited` | `none`.

### `ConnectivityCheckEnabled`

Read property on the same object. If **false**, NM may still return a cached `Connectivity`, but forced HTTP checks are not available globally.

**This machine (2026-11-28):** `ConnectivityCheckEnabled=false`, `ConnectivityCheckAvailable=false`, yet `CheckConnectivity` returned `u 4` (FULL) and `nmcli … check` printed `full`. Treat enabled=false as “don’t rely on portal detection”; offer manual fallback for portal/orange UX.

### Manual fallback (user-triggered only)

One HTTP HEAD/GET, 5 s timeout, same class as NM’s internal check URI (e.g. `http://nmcheck.gnome.org/check_network_status.txt` or a stable HEAD to a known host). Map success → FULL (4), odd status → LIMITED (3), error → NONE (1). **Never** on every tab load.

### Preferred stack

**NetworkManager first** (portal-aware). systemd-networkd second.

---

## 2. systemd-networkd fallback (no portal detection)

Subscribe to standard **`PropertiesChanged`** on:

- Manager: `/org/freedesktop/network1` · `org.freedesktop.network1.Manager`
- Optional links: `/org/freedesktop/network1/link/{ifindex}` · `…Link`

| networkd `OperationalState` | ASX indicator |
|-----------------------------|---------------|
| `routable` | Green / hidden |
| `degraded` | Orange limited |
| `offline` / `off` / `no-carrier` | Red offline |

Also useful: `OnlineState`, `CarrierState`, `AddressState`, IPv4/IPv6 variants (`emits-change`).

Initial read: Manager `Describe()` → JSON of links, or read properties directly.

**Gap vs NM:** networkd says “routable IP” without verifying internet reachability. Captive portals often look **green**. Prefer NM when present.

**This machine:** NetworkManager **active**; `systemd-networkd` / `org.freedesktop.network1` **inactive** — networkd path is compile-time/runtime fallback only.

Marshal D-Bus callbacks to GTK via `glib::idle_add_local` (or equivalent), never paint from the zbus task alone.

---

## 3. Summarize Page vs Summarize Site

### Summarize Page (per-tab) — Phase 3 / LLM layer later

**Does not fetch sitemaps. Must not.**

```
Right-click / command → Summarize
  → evaluate_javascript on THAT tab’s WebView only
  → extract title, meta description, article/main/body text
  → bridge → summary → UI
```

- HTTP from Satellite for this feature: **0** (JS eval only)
- Time: ~2–6 s
- Lane: small (`sol`-class) when LLM exists
- `FEATURE_SUMMARIZE` stays **default false** until LLM bridge is intentional

### Summarize Site… — Phase 5 (separate feature, separate menu label)

Sitemap discovery + capped crawl + composite summary. **Different name** in the menu:

```
Summarize              ← current page only
Summarize Site…        ← robots.txt / sitemap / ≤50 pages (Phase 5)
```

Discovery sketch:

1. `{origin}/robots.txt` → `Sitemap:` lines  
2. Else probe `/sitemap.xml`, `/sitemap_index.xml`, `/wp-sitemap.xml`  
3. Sitemap index: follow children, max depth 3  
4. Cap **50** `<loc>` URLs; fetch ≤5 concurrent; ≤500 words/page extract  
5. Bridge lane with larger context (`terra`-class); render wide popover or new tab  

Ongoing cost: **0** (user-triggered one-shot). Do **not** fold this into `FEATURE_SUMMARIZE` page path. Prefer mothership `fweb`/`asxbot` patterns for site crawl rather than bloating WebKit chrome.

| | Summarize Page | Summarize Site… |
|--|----------------|-----------------|
| HTTP | 0 | ~52 (robots + sitemap + pages) |
| Time | 2–6 s | 15–60 s |
| Payload | ~one page | capped multi-page |
| Phase | LLM-on (after deterministic research) | Phase 5 |

---

## Implementation order (when coding)

1. NM proxy + property subscribe + `CheckConnectivity` on the three triggers; clickable indicator dots.  
2. If `ConnectivityCheckEnabled` false → manual HEAD fallback for user-forced checks.  
3. If NM absent → networkd `PropertiesChanged` mapping (no portal orange unless manual check).  
4. Summarize Page behind `FEATURE_SUMMARIZE` when LLM ships — page eval only.  
5. Summarize Site… as a **new** feature flag / menu item later.

## Non-goals

- No ambient connectivity spam  
- No sitemap logic inside Summarize Page  
- No enabling `FEATURE_SUMMARIZE` in this note’s ship  
- No relay of Hermes break methods into this surface  
