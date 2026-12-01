# Deterministic → probabilistic reason pipeline (Phase A+B)

**Date:** 2026-11-29  
**Lock:** Rust/Python facts first; LLM only ranks/explains FactSheet; never invents citations.

## Architecture
- **Local / offline:** `crates/asx-fact` — pure Rust FactSheet + 4 checkers (zero I/O).
- **Bridge:** `POST http://127.0.0.1:4124/agent/reason` via `asx_reason.py` (Python mirror).
- **Not** a Chrome extension. Semisonic VPS = later deploy of the same API.
- `FEATURE_SUMMARIZE` stays OFF. LLM escalation reserved (`escalate_llm`); currently always `escalated: false`.

## Phase A — SHIPPED
Crate `asx-fact` workspace member:
- `FactSheet`, `Confidence`, `SourceRef`, inputs for sol/lien/notarial/contradiction
- Checkers: SOL (NMSA 37-1-4 shape), lien (47-16-6(B) shape), notarial completeness, cross-doc contradiction
- Golden tests (5): lien payment-before-record, notarial missing stamp + Aletheia HOLD, §1983 timely, 311 date gap, Monell name mismatch
- `cargo test -p asx-fact` green

## Phase B — SHIPPED
- `external-tools/asx-browser/bridge/asx_reason.py`
- Bridge routes `/agent/reason` (+ aliases); health adds `reason: ready`, `reason_llm: off`
- Aletheia: incomplete → `HOLD — record incomplete. Missing: …`

## Phase C — SHIPPED
- `features/asx_reason` GTK side panel (pure widgets, no second WebView)
- Palette **Reason** / `Ctrl+Alt+E`
- Query + JSON context + Aletheia switch; Fact Sheet list + DETERMINISTIC/PROBABILITY LAYER + HOLD
- Local `asx-fact` always; bridge `/agent/reason` when health `reason:ready`
- Flags: `features.reason` default ON; `features.reason_llm` default OFF
- Installed `~/.local/bin/asx-satellite`

## Semisonic model source (lock)
HF + GitHub both: see `2026-11-29-asx-semisonic-hf-github-models.md`. Router Q8 is tight; Q4_K_M preferred for headroom. Reason path stays FactSheet-first.

## Non-goals (still)
Chrome extension, Semisonic TLS deploy, full Counsel GATE runtime, enabling Summarize.
