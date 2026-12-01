# ASX Satellite → Brave.ai: build summary + Copilot vs shipped vs remaining

**Date:** 2026-11-28  
**Product:** ASX Satellite (Alison Scorpion Satellite) — thin Rust/GTK4 shell over system WebKitGTK  
**Binary:** `~/.local/bin/asx-satellite` (Copper 0.6.4 lineage)  
**Stance:** Deterministic research browser first; Leo-class LLM / agentic browsing deferred.

---

## Paste-ready summary for Brave.ai

ASX Satellite is a Linux research browser built as a native WebKitGTK shell (not Chromium, no Chrome extension API). The design goal matches Brave’s privacy rails—local-first, Incognito/Private isolation, no cloud training on browsing—but ships the **pre-LLM layer** first: tools that turn open tabs into structured local artifacts a human (or later Leo-class model) can trust.

**What we built (this arc):**

1. **Research chrome** — Containers (named sessions with own cookies), tab groups, Search All Tabs, named Sessions (save/load/merge/Open Session), Export As, Tab Notes, Deep Thought Brief (form 42: deterministic evidence ledger from open tabs+notes, no LLM), Activity Log.
2. **Privacy / ops** — Incognito Container (forces Private tabs), ClearURLs (strip `utm_`/`fbclid`/`gclid`…), connectivity scorpion (green/red/orange), Cloudflare **WARP VPN per container** (SOCKS5 proxy mode on `127.0.0.1:40000`; toggle Edit Container / Ctrl+Alt+V; other containers stay direct).
3. **Extension-parity natives** (no Chromium marketplace) — Full-page screenshot, Dark Reader (CSS invert; fork `prefers-color-scheme` still later), Momentum-style Cosmic new tab, Vimium-ish Alt+ tab keys, Startup Hibernation (background tabs sleep on restore).
4. **UX polish** — Cross-window tab move, workspace strip (New/Open/Save Session), expanded window drag (newtab Cosmic whitespace + sidebar chrome), Cosmic dark blank fill, Brave Search default + custom engine URL.

**Explicitly not built yet (aligned with Brave’s later stages):** Summarize/Leo, agentic browsing, uBlock-class network blocking, WebKit fork PrefetchCache/prerender, hibernation *reap*, splash screen, Complexity Auto→bridge wiring, Evidence @-ledger / Research Skills / pattern graph / page-hash watchers.

**Architecture note for Brave:** One Satellite window ≈ one process ≈ one WebKit network context family. VPN isolation is per-Container via `NetworkSession` proxy to a single system WARP instance in proxy mode (not a full-tunnel hijack). Agentic work stays out of scope until the deterministic evidence surface is solid.

---

## Comparison chart: Copilot discussed → shipped → remains

Sources: Copilot Open WebUI→Container sketch, Copilot inbox handoff, `2026-11-28-asx-native-features-vpn.md`, Brave consult note, ship notes through WARP/drag.

### A. Extension / native feature parity (Copilot + Grok ROI table)

| Feature | Discussed (Copilot / design) | Shipped | Remains |
|---|---|---|---|
| ClearURLs | Strip tracking params on navigate | **Yes** — `features.clear_urls` | — |
| GoFullPage | Full-document screenshot | **Yes** — Ctrl+Shift+P | PDF export optional |
| Dark Reader | Per-site / global page dark | **Yes** — CSS invert (Option B); Ctrl+Alt+D | **Fork Option A** `prefers-color-scheme` override |
| Momentum new tab | Clock + session hint | **Yes** — Cosmic `about:newtab` | Richer widgets optional |
| Vimium keys | Keyboard tab nav | **Yes** — Alt+J/K/T/X/U/G | Link hints / full Vimium map |
| uBlock-class blocking | NetworkProcess filter + blocklist | **No** | **Next major** (~2 hr Grok estimate) |
| Password manager | `pass` / libsecret | **Struck** — already in Copper Linux | — |
| VPN / Compatibility Container | WireGuard per container → **WARP proxy** | **Yes** — WARP SOCKS5 + `vpn_enabled` + toggle + badge | Multi-context-in-one-window; Proton Flatpak path |
| Window drag on whitespace | UX catch on Cosmic newtab | **Yes** — `asxWindowDrag` + column `WindowHandle` | — |

### B. Research / Brave-inspired surface

| Feature | Discussed | Shipped | Remains |
|---|---|---|---|
| Containers (rename Space→Container) | Copilot sketch | **Yes** | — |
| Tab groups / organizer | Brave Tab Focus spirit | **Yes** | — |
| Search All Tabs | Brave Tab Search | **Yes** — side panel, skip Incognito | Dialog variant if threat model needs it |
| Sessions + Open Session | Research sets | **Yes** — New Window / Here / Append | — |
| Startup Hibernation | RAM / sleep background | **Yes** — throttle/sleep | **Reap** mode (drop WebView) |
| Export As / Tab Notes | Clipper-class | **Yes** | — |
| Deep Thought Brief (form 42) | Brave multi-tab → local evidence | **Yes** — Ctrl+Shift+B, no LLM | LLM fill-in later |
| Activity / Alerts / Blocks | Time awareness | **Partial** — log + alert toast; Blocks stub | Hard Blocks + threshold UI |
| Incognito Container | Privacy rail | **Yes** — forces Private | — |
| FEATURE_SUMMARIZE / Leo | Brave Leo | **OFF** | Opt-in Summarize Page (then Site) |
| Agentic browsing | Brave agentic isolated profile | **Deferred** | Isolated Research Profile + audit trail |
| Evidence @-ledger / case files | Brave consult #2 | **No** | Named evidence sets |
| Deterministic Research Skills | Brave consult #3 | **No** | Saved extract pipelines |
| Cross-tab pattern graph | Brave consult #5 | **No** | Domain/token graph export |
| Scheduled page-hash watchers | Brave consult #6 | **No** | Local change alerts |

### C. Copilot sketch / chrome gaps

| Feature | Discussed | Shipped | Remains |
|---|---|---|---|
| Complexity · Auto menu | Copilot stub | **Stub only** | Auto heuristic + ASX bridge handoff |
| New files / notes openers | Copilot | **Legacy folder open** | v2 picker |
| Compatibility Container (Flatpak WebKit / Proton gate) | Copilot / Proton | **WARP Compatibility path shipped** | Flatpak WebKit / Proton-specific still open |
| Splash + product naming lock | Design | **Design locked**; splash **not coded** | GTK splash dwell ~1.5 s |
| Speculative warm-up | Session speed | **v1** visit_stats + DIY DNS | PrefetchCache / preconnect / prerender (**fork or upstream**) |
| Lazy-load UserScript | Session addendum | TODO stub only | Inject `loading=lazy` |
| Cross-window tab move | Multi-window research | **Yes** | — |
| Connectivity scorpion | Ops | **Yes** + WARP badge | — |

### D. Explicitly out of Satellite chrome (Copilot owns elsewhere)

| Item | Owner |
|---|---|
| Corpus / Phase H / Poe lanes | Copilot (inbox handoff) |
| Full ASX mothership crawler / fweb | Wider ASX suite, not Satellite binary |

---

## Scorecard (extension-parity ship goal)

| Bucket | Count |
|---|---|
| Discussed in Copilot/design + **shipped** | ClearURLs, FullPage, Dark Reader (B), Newtab, Vimium, WARP VPN, Sessions/Hibernation, Deep Thought, Search All Tabs, Incognito Container, groups, notes, export, activity (partial), drag |
| Discussed + **still open** | uBlock, Dark Reader fork (A), Prefetch fork, splash, Complexity Auto, Summarize/Leo, agentic, Evidence ledger / Skills / graph / watchers, Blocks hard, hibernation reap |
| Struck / N/A | Password manager (`pass` already in Copper) |

**Extension-parity core (ClearURLs → WARP, excluding uBlock):** essentially complete for v1.  
**Brave Leo / agentic track:** intentionally not started; Deep Thought Brief is the deterministic stand-in.

---

## Suggested ask back to Brave.ai

1. Does the WARP-per-container + Incognito Container model match Brave’s isolation story well enough for a “Compatibility Container”?
2. Should Satellite’s next Brave-aligned step be **uBlock-class blocking**, **Summarize Page (opt-in local model)**, or **Evidence @-ledger** before any agentic profile?
3. Any objection to keeping agentic browsing deferred until the evidence ledger is user-auditable?
EOF