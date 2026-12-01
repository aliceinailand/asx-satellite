# ASX Satellite ↔ Brave.AI / Copilot feature inventory (refreshed)

**Date:** 2026-11-28 (post Open Session / hibernation / foot name)  
**Sources:** Brave consult note, Copilot Open WebUI→Container sketch + inbox handoff, ship notes, `asx_safety/features.rs`, live tree.

## Shipped (in `asx-satellite` today)

| Feature | Brave / Copilot inspiration | Status |
|---|---|---|
| Container rename (Space → Container) | Copilot Open WebUI sketch | **Shipped** |
| Foot active-container name (read-only, next to scorpion) | Copilot/Container UX | **Shipped** (header still renames) |
| Complexity · Auto menu (lane stubs) | Copilot auto / Brave complexity | **Stub shipped**; Auto heuristic + bridge **not** wired |
| External tools / notes folder openers | Copilot New files / New notes | **Shipped** (legacy actions; strip icons now Group/Notes) |
| Tab groups (establish / add / collapse) | Brave Tab Focus / organizer | **Shipped** |
| Dark about:blank Cosmic fill | Sketch | **Shipped** |
| Brave Search default + custom URL | Product choice | **Shipped** |
| Search All Tabs (`Ctrl+Shift+F` side panel) | Brave Tab Search / Tab Focus | **Shipped** (local-only, skip Incognito) |
| Named Sessions save/load/merge/import/export | Research sessions | **Shipped** |
| **Open Session** popover (New Window / Open Here / Append) | Session loop / Brave research sets | **Shipped** (`Ctrl+Shift+O`, strip+topbar) |
| Debounced autosave → `autosave/default.json` | Session persistence | **Shipped** (2s); crash file still `working-session.json` |
| Startup Hibernation (sleep background on restore) | Brave/RAM / Copper sleep | **Shipped** (FEATURE_HIBERNATION default ON; reap mode later) |
| Export As (HTML/MD/TXT) | Research export | **Shipped** |
| Tab Notes (`notes.json`) | Copilot notes surface | **Shipped** |
| Deep Thought Brief form 42 (`Ctrl+Shift+B`) | Brave multi-tab context → local evidence | **Shipped** (deterministic, no LLM) |
| Activity Log + Alerts toast + Blocks stub | Research time awareness | **Shipped** (Blocks = stub toast only) |
| Incognito Container → Copper Private tabs + foot eye | Privacy rail (Brave Private) | **Shipped** (container forces Private; per-tab eye for lighter don’t-record) |
| Connectivity scorpion (green/red/orange) | Ops chrome | **Shipped** |
| Cross-window tab move (DnD + D-Bus + Move to window…) | Multi-window research | **Shipped** |
| Inspect Tab / View Tab Source vs page Inspect Element / View Source | Devtools UX | **Shipped** |
| Workspace strip: New / Open / Save Session + Group + Notes | Sketch icons (repurposed) | **Shipped** |
| FEATURE_SUMMARIZE | Brave Leo summarize | **OFF** / deferred |
| ASX-smol bridge health | Copilot agent path | Probe only; full reasoning deferred |
| Product GitHub repo `aliceinailand/asx-satellite` | Product ownership | **Exists** (distinct from `copper-asx`) |

## Discussed — not fully implemented (gaps)

| Item | Source | Notes |
|---|---|---|
| Speculative warm-up (visit_stats + DIY DNS) | Session restore speed | **v1 SHIPPED** (visit_stats + DIY DNS); prerender / fork PrefetchCache still design-only |
| ClearURLs | Privacy | **SHIPPED** (default ON) |
| Full-page screenshot | Research export | **SHIPPED** (Ctrl+Shift+P) |
| Splash / intro + ASX Satellite naming | Brand polish | **Design locked** `2026-11-28-asx-splash-and-naming.md`; Container=session, Satellite=relay |
| Dark Reader (page dark CSS) | Dark Reader ext | **SHIPPED** (Ctrl+Alt+D / global toggle) |
| New Tab page | Momentum | **SHIPPED** (Cosmic clock + session list) |
| Vimium-ish keys | Vimium | **SHIPPED** (Alt+J/K/T/X/U — Alt so pages keep typing) |
| uBlock-class blocking | Feature parity | **Still next** |
| Compatibility Container + VPN | WARP proxy (was WireGuard) | **SHIPPED** — Cloudflare WARP SOCKS5 `127.0.0.1:40000`, `Space.vpn_enabled`, Ctrl+Alt+V, scorpion 🔒 |
| Window drag on Cosmic whitespace | UX | **SHIPPED** — `asxWindowDrag` + column `WindowHandle` |
| Hibernation **reap** mode (terminate WebView / about:blank) | RAM vs throttle | Startup Hibernation shipped (sleep); reap still later |
| Complexity Auto-detect heuristic + ASX bridge handoff | Copilot sketch + Brave prompt | Prompt written; **not coded** |
| New files/notes v2 picker | Copilot sketch | Still opens parent folders |
| Lazy-load UserScript (`loading=lazy` / preload=none) | Session addendum | TODO stub in `page_created` only |
| Hibernation **reap** mode (vs throttle) | Plan review | v1 = Copper sleep / throttle; reap Settings path later |
| Evidence @-ledger / case files | Brave consult #2 | Not started |
| Deterministic Research Skills pipelines | Brave consult #3 | Not started |
| Isolated Research Profile + audit trail | Brave consult #4 | Not started |
| Cross-tab pattern graph | Brave consult #5 | Not started |
| Scheduled page-hash watchers | Brave consult #6 | Not started |
| Hard Blocks / interstitial | Phase 4 | Stub only |
| Per-domain alert threshold UI | Phase 4 | JSON only |
| Summarize Page / Site (Leo-class) | Brave Leo | Explicitly deferred |
| Agentic browsing | Brave agentic | Explicitly deferred |
| Compatibility Container (Flatpak WebKit / Proton) | Copilot sketch / Proton gate | Discussed; not shipped |

## Copilot lane review

- Inbox `from_grok_satellite_workspace_stubs_20261128.md`: Copilot owns corpus/Phase H/Poe — **not** Satellite chrome.
- Sketch (`docs/asx-satellite/troubleshoot/container-workspace-sketch.md`): Container, Complexity stubs, files/notes openers, Compatibility Container note — chrome items stubbed or shipped as above; **Compatibility Container** and **Complexity Auto wiring** remain gaps.
- No additional Satellite feature specs found in Copilot outbox beyond that sketch.
