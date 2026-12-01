# FMS + voice + retention — design lock (2026-11-29)

**Status:** DESIGN LOCK + thin scaffold this pass (voice deliver + FMS bridge hooks). Full findex UI / Construct remain parked.

## One-sentence (FMS)

The file is never “in the AI’s head.” The **map** is. The AI queries the map; the sealed file is touched only when the map is insufficient; the map grows; the file leaves.

## RAG vs FMS

| | RAG / big context | FMS (ASX) |
|---|---|---|
| Working set | Raw chunks / whole files in window | FIndex maps + FactSheet + Container metadata |
| Persistence | Conversation / vector store (replay) | Sealed file (content-addressed) + growing map |
| Cross-turn | Re-retrieve / re-read | Sense metadata gradient; extract gap only |
| Failure | Lost-in-the-middle; “I don’t have that” | Map miss → targeted extract → append map |
| Cost of knowing | Tokens | Free (deterministic) |

Librarian metaphor: file = library book; FIndex = catalog; LLM = librarian. Catalog first; pull one page; put the book back.

## Bacterium / environment (architecture, not brand copy)

- LLM = bacterium (no persistent self-memory across sessions).
- Container = medium / environment.
- Metadata (FIndex, FactSheet, patterns, contradictions) = chemical gradient.
- File = sugar (substrate). Processing consumes the need to re-hold the sugar; ATP = maps + FactSheet left in the environment.
- Quorum / Container: contradiction signals live in Container metadata (SV65H-class), not in the LLM’s “memory.”
- Loop: `begin → process → reason → result → end → (silence)`. Next session starts at zero; environment is richer.

## Voice = template, not model

Deterministic `voice.deliver(fact_sheet, tier)` wraps **all** answers (Python or LLM) in one Alison delivery. Seam invisible. HOLD / verified / inference / speculation each have fixed shapes. ~0 ms. No persona LLM.

## Retention (corrected)

Researchers do not return for “one more try” of the same answer. They return for the **next question in the same Container**, with maps / FactSheet / contradiction flags already accumulated. Lock-in = Container metadata time-cost, not token addiction.

| Free (knowing) | Paid 1 op (thinking) |
|---|---|
| Lien / contradiction / notarial / FactSheet / HOLD | Explain why / synthesize / draft / Construct generate |
| FIndex, Find in Container, offline | Deep reason / GPU rare path |

**User pays for thinking, not knowing.**

## Scaffold shipped this pass

1. `bridge/voice.py` — `deliver()`; wired into `/agent/reason` response text.
2. Rust `features/asx_voice` — same shapes for local Reason path (offline).
3. `bridge/asx_fms.py` + routes:
   - `POST /agent/fms/seal` — hash + seal record (bytes identity).
   - `POST /agent/fms/findex` — invoke PATH `findex` on sealed/original path (best-effort).
   - `POST /agent/fms/query` — metadata-first stub (maps dir lookup; no LLM).
4. Design note cross-links Construct lock.

## Non-goals this pass

- Full FMS vault / Postgres / Merkle evidence pack UI.
- Construct canvas.
- Enabling FEATURE_SUMMARIZE.
- Vector / embedding “memory” layer.
