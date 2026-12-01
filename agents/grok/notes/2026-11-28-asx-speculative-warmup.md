# Speculative warm-up (session restore) — design lock

**Date:** 2026-11-28  
**Status:** Design only. No code yet.  
**Product constraint:** ASX Satellite ships against **system WebKitGTK** (`libwebkitgtk-6.0-4`). Thin Rust/GTK shell; no bundled Chromium. A custom WebKitGTK fork is a packaging decision, not the default path.

## Correct wording

Keep a visit-frequency tracker. On session open, show tabs immediately (title/URL). Speculatively warm top sites: DNS-prefetch domains; optionally preconnect/prefetch (if API exists); optionally prerender 1–2 top URLs. Do not fully load every tab until focus.

| Term | What it does | WebKitGTK today |
|---|---|---|
| DNS prefetch | Resolve hostname early (~20–120 ms) | Built-in `enable-dns-prefetching` deprecated/ignored since ~2.48 → **DIY** (`lookup_host`) is the reliable path |
| Preconnect | TCP+TLS early (~100–300 ms) | Internal `PreconnectTask` (also `<link rel="preconnect">`). **No public embedder API** unless forked |
| Prefetch | Fetch main doc into NetworkProcess PrefetchCache; no render | Internal `PrefetchCache` (also `<link rel="prefetch">` direction). **No public embedder API** unless forked |
| Prerender | Full load+render in hidden context; ~0 ms switch | **Removed** visibility prerender (2020). App-side hidden WebView only |

The visit tracker is a **ranking signal** (`~/.config/asx-satellite/visit_stats.json`), not a WebKit feature. It orders restore and decides whether to spend RAM on prerender.

## Fork correction (internal machinery)

Earlier “no public API = end of story” was incomplete. Trunk already has:

- `Source/WebKit/NetworkProcess/PreconnectTask.cpp`
- `Source/WebKit/NetworkProcess/cache/PrefetchCache.cpp`

A WebKitGTK **fork** could expose roughly:

- `webkit_web_context_preconnect(context, host)` → PreconnectTask (~1 day IPC)
- `webkit_web_context_prefetch_uri(context, uri)` → PrefetchCache::store (~1–2 days IPC)

**Satellite today does not ship a WebKit fork.** Until that packaging choice is made, treat fork expose as a tracked option, not v1 work. Upstream patches are preferred over a long-lived private WebKit.

### PrefetchCache expose sketch (fork / upstream)

Mechanical IPC pattern (serializers from `.messages.in`):

1. `NetworkProcess.messages.in` — `PrefetchURL(url, origin)` (or SessionID + URL)
2. `NetworkProcess.cpp` — start a page-less `NetworkResourceLoader` with prefetch semantics (`isCrossOriginPrefetch` / FetchOptions::Mode::Prefetch) so existing `didReceiveResponse` → `prefetchCache().store()` path runs
3. `NetworkProcessProxy.cpp` — fire-and-forget send
4. GTK C API — `webkit_web_context_prefetch_uri(context, uri[, origin])` → proxy

Same idea for preconnect → existing `PreconnectTask`.

**Eviction today = TTL only (not LRU).** Storage is `HashMap` + `m_sessionExpirationList` (bug 195623): `store` / `take` / `clearExpiredEntries` (~1 s) / `clear(session)`. Default TTL **~5 s**.

**Fork target: LRU for space + TTL for time**

| Piece | Choice |
|---|---|
| Structure | LRU list (MRU front) + URL→iterator index (`std::list` + hash index is enough) |
| Budget | **10 MB** default (`webkit_web_context_set_prefetch_cache_size`) — ~20 × 500 KB |
| Evict | On `store`, before insert (reject single entry > budget) |
| TTL | Keep secondary guard at **60 s** (unused entries die even if not LRU victims) |
| `take` | Move to MRU then remove (consumed prefetch) |
| Fragmentation | **Ignore at this scale** (~20–50 nodes). Slab allocators are Memcached-scale; revisit only at 1000+ concurrent prefetches |

Why both: pure LRU leaves never-clicked session prefetches forever; pure TTL can thrash under a burst. LRU = space pressure; TTL = time pressure.

**Races (NetworkProcess main runloop is single-threaded):** IPC handlers + TTL `Timer` do not overlap mid-handler. Prefer `take` that **moves** SharedBuffer out; expire/`remove` on missing key = no-op. **Store vs store:** first wins (`if contains(url) return`). Multi-thread only if a dedicated prefetch thread appears later (`shared_mutex`).

Cap concurrent NetworkProcess prefetches at **3–5**; queue the rest. IPC ~negligible. Throttle ~1000 msg/s (bug 214048) — batch 50-tab bursts.

### Preconnect: stock = silent; fork = optional result + retry

**Stock WebKit:** PreconnectTask failures (legacy TLS, bad cert, TCP timeout, reset) are fire-and-forget — **no UIProcess callback** (e.g. bug 215424). Worst case = wasted speculation; real nav unaffected. NetworkProcess crash mid-handshake is pre-existing.

**Fork optional:** IPC `PreconnectResult(domain, success, errorCode)` → WebKitWebContext signal → Rust retry with **full jitter**:

`delay = random(0, min(cap, base × 2^attempt))` — base **100 ms**, cap **5 s**, max **2** attempts. No fixed-interval herd. Prefetch HTTP `Retry-After` (if ever) respected exactly; TCP/TLS preconnect has no header.

| Error | Retry? |
|---|---|
| TCP timeout / refused / TLS timeout | Yes (≤2×, full jitter) |
| Invalid cert / legacy TLS | No |
| DNS | No here (DIY DNS step owns it) |

Reply IPC cost ≈ µs × N domains. **Desktop v1 without fork:** stay silent; no retry UI.

### Battery / power tiers

Desktop AC: ~20 preconnects ≈ tens of mJ — **no gate in v1**.

Mobile Chrome “Preload pages” battery drain is radio/CPU wake — different class. If Satellite later targets laptop-on-battery / tablet:

| Power | Preconnect | Prefetch | Prerender |
|---|---|---|---|
| AC / >50% | ✅ ~20 | ✅ ~3 | ✅ ~2 |
| 20–50% | ✅ ~10 | ❌ | ❌ |
| <20% or battery-saver | ❌ | ❌ | ❌ |

Defer power gate until laptop/tablet is a product target.

### Prerender: mapped vs unmapped (rAF)

Rule: **mapped** widget → `visibilityState === "visible"` → rAF ~full rate. **Unmapped** → hidden → rAF **0/s**, timers ~1 Hz. Feature flags can restore timer throttling; they do **not** restore rAF without a mapped visible toplevel.

| Path | Stack | rAF | User sees? | Notes |
|---|---|---|---|---|
| Unmapped / never-shown WebView | GTK4 | 0/s | No | Accept “DOM ready, not painted”; first paint ~16–50 ms on activate |
| X11 off-screen mapped window | GTK4 | ~full | No | `move` past monitors + skip-taskbar; primary v1 for X11 |
| Near-transparent mapped Popup | GTK4 Wayland | often still broken | Faint rect | Fully `opacity 0` may never map (gtk#8047); use tiny alpha (e.g. 0.004). Compositor may set `xdg_toplevel` **suspended** → WebKit still throttles |
| GTK3 `OffscreenWindow` | webkit2gtk-4.1 | ~full | No | Dual-stack (main UI GTK4 + GTK3 prerender) — what some embeds do; packaging cost |
| Fork: disable occlusion check | WebKitWebViewBase | force Visible | N/A | ~10-line `enable-occlusion-detection` settings; Linux analog of macOS occlusion API |
| In-WebKit hidden Frame | WebProcess | ideal | No | PrerenderManager-class; 2–3 weeks; skip for now |

**Wayland v1 stance:** do not require a perfect invisible painted prerender. Prefer unmapped WebView + “DOM ready” fallback, or skip prerender on Wayland until fork occlusion flag / better compositor path. X11 gets off-screen mapped windows.

Focus steal: Popup/toplevel can grab focus — `set_focusable(false)` / clear focus after present; or skip prerender on Wayland in v1.

## App-side ladder (v1 without fork)

1. **`visit_stats.json`** — count registrable domains on `load_changed` → LOADED; skip Private/Incognito.
2. **DIY DNS warm** on session load — top N hosts (default 20) via thread/`lookup_host`; fire-and-forget.
3. **Hidden-WebView prerender pool** (optional Settings) — cap 1–2; idle timeout; X11 off-screen mapped; Wayland = DOM-ready fallback or off.
4. Rely on existing **disk cache** + **process cache** (`PrimaryWebBrowser`) for the rest.

Do **not** confuse with hibernation:

| Feature | Goal |
|---|---|
| Startup Hibernation (shipped) | Sleep background on restore → CPU; later **reap** mode for RAM |
| `set_backgrounded(TRUE)` | Throttle timers/rAF/CSS; **~0 MB RAM** |
| Speculative warm-up | Speed first paint of top tabs after restore |
| Reap hibernation (later) | Kill WebView / about:blank → real RSS drop; cold resume |

## Speed index (honest math, ~50 ms RTT)

Per-tab savings (order of magnitude):

| Mechanism | Saves | Typical | Cost |
|---|---|---|---|
| DIY DNS | resolve | 20–120 ms | ~0 |
| Preconnect | TCP+TLS | 100–300 ms | idle sockets |
| Prefetch | main document GET | 200–800 ms | 100–500 KB + **5 s TTL** |
| Prerender | render pipeline | 0 ms switch (if painted) | ~15–160 MB / view |
| Process + disk cache | free | 100–500 ms | already on |

Front-loaded win for a 5–10 tab session: warm top **2–3** domains → those tabs feel ~100–300 ms instead of ~2–3 s; rest normal with warm DNS. Preconnect+prefetch without prerender ≈ **~2–3 s** off perceived session-load for near-zero RAM. Prerender adds instant switch at ~50 MB for top 2.

Risks to budget for: wasted prefetch after TTL; focus steal; process-cache zombies on destroy (unref carefully); concurrent fetch cap.

## Recommended build order

| # | Work | Where | When |
|---|---|---|---|
| A | visit_stats + DIY DNS on session open | copper-app | First code ship |
| B | Settings: `speculative_warmup`, `dns_prefetch_max_domains`, `prerender_max_pages` (default 0) | Settings | With A or right after |
| C | Prerender pool (X11 off-screen; Wayland fallback/off) | copper-app / shell | After A stable |
| D | Expose preconnect/prefetch (+ optional TTL bump, occlusion flag) | **WebKitGTK fork or upstream** | Only if A–C insufficient and packaging accepts custom WebKit |
| E | In-WebKit PrerenderManager | WebProcess | Research; skip for now |

## Settings sketch (when coded)

- `speculative_warmup_enabled` (bool, default true for DNS only)
- `dns_prefetch_max_domains` (int, default 20)
- `prerender_max_pages` (int, default 0, max 5)
- `prerender_idle_timeout_s` (int, default 120)
- Later (fork): `prefetch_ttl_s` (60), `prefetch_cache_size_bytes` (10 MiB), preconnect-completed signal + retry, `enable_occlusion_detection`
- Later (laptop/tablet): power-tier warm-up gate

## Related shipped work

- Open Session popover + Startup Hibernation — `2026-11-28-asx-session-open-hibernation-ship.md`
- Autosave 2s debounce → `autosave/default.json`
- Inventory gap: Complexity Auto, lazy-load UserScript, reap mode, this warm-up ladder
