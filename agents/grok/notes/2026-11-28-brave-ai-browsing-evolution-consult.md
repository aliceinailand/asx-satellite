# Brave.AI / AI-browsing evolution consultation → ASX Satellite

**Date:** 2026-11-28  
**Live Brave.AI chat:** **Did not run.** browserops listed zero tabs; yolo-chrome-mcp returned “Chrome extension is not connected.”  
**Substitutes (Brave primary sources):**
- https://brave.com/blog/leo-roadmap-2025-update/ — Multi-Tab Context, Tab Focus, agentic AI with guardrails, @ attachments, Skills, on-device/BYOM, deep research roadmap
- https://brave.com/blog/ai-browsing/ — Agentic browsing in isolated profile, opt-in, alignment checker, open-tab auditability, no training on user data
- https://support.brave.app/hc/en-us/articles/38614934646029 — Multi Tab Context privacy (local chat history; discard server context after response)
- https://support.brave.app/hc/en-us/articles/35200007195917 — Tab Focus Mode (titles/domains only to Leo; skip Private/Tor)
- https://brave.com/blog/browser-ai-e2ee/ — E2EE + TEE for Leo chats (verifiable privacy)

## Dialogue summary (reasoned with Brave’s published trajectory)

Brave’s evolution path: **companion → multi-tab context → tab organizer → agentic browsing in an isolated profile**, with privacy as the non-negotiable rail (opt-in, no training, local history, isolated storage for agents). Satellite agrees on privacy rails but ships the **pre-LLM layer** first: deterministic research tooling that turns open tabs into structured local artifacts. LLM/Summarize stays deferred so the research surface works without a model.

Brave stresses that agentic browsing is dangerous (prompt injection, misaligned actions) and therefore isolates the agent profile and keeps actions visible. Satellite’s answer for now: **do not agent-navigate**; instead **structure what the human already opened** into a Deep Thought–style answer form (42) that later LLMs can fill without inventing evidence.

## Novel feature ideas (≥3) beyond Sessions / Search All Tabs / Notes / Export / Activity

1. **Deep Thought Brief (form 42)** — *chosen to ship*  
   Deterministic transform: open research tabs (+ notes) → ordered evidence ledger (E1…En) + open variables + provisional answer shell + connection hints (shared domains / title-token overlap). Local JSON+MD under Satellite config. No LLM. Metaphor: Hitchhiker’s Deep Thought answers with a structured form (“42”); Satellite emits the **form** over live tab state.

2. **Evidence @-ledger / attachment set** (Brave: @ tabs, bookmarks, history)  
   Explicit user-selected evidence set persisted as a named “case file,” independent of current window — for later Summarize.

3. **Deterministic Research Skills** (Brave: Skills / prompt chains)  
   Saved extract pipelines without LLM: e.g. “all H1+URLs+notes → dossier table”; “domain cluster report.”

4. **Isolated Research Profile + audit trail** (Brave: agentic isolated profile)  
   Separate container whose navigation log is append-only and human-reviewable before any future agent acts.

5. **Cross-tab pattern graph** (Brave: identify patterns between sources)  
   Local graph of tabs by domain family + shared tokens; export Graphviz/JSON for research maps.

6. **Scheduled page-hash watchers** (Brave: tasks/scheduling / monitor pages)  
   Deterministic content-hash or title-change alerts (Activity’s cousin) — no cloud.

## Choice for this goal

Ship **#1 Deep Thought Brief (form 42)** fully: pure transform + persistence + palette command + feature flag + unit test. Holds the Brave multi-tab / privacy / citation spirit while staying deterministic.

## Evolution stance (Satellite ↔ Brave)

| Brave direction | Satellite response now |
|-----------------|------------------------|
| Multi-tab AI context | Local evidence ledger from tabs+notes |
| Tab Focus organize | Sessions + groups already; Brief freezes a research slice |
| Agentic browsing | Deferred; Brief is human-curated input for future agents |
| E2EE / TEE / no training | Brief never leaves device |
| Skills / deep research | Brief = first skill output shape (answer-form) |

