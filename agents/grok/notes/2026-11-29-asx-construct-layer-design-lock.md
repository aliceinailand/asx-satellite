# ASX Construct layer — design lock (2026-11-29)

**Status:** DESIGN LOCK only. No scaffold, no panel, no WebKit canvas yet. Alice chose note-only this pass.

## One-sentence definition

The Construct layer is the workspace where **verified data** becomes a **manipulable artifact**, and the user can iterate on it **for free** as long as they do not ask the system to assert something the FactSheet does not support.

## Three-layer stack (visible)

| Layer | Role | Cost | Online/Offline | Status |
|---|---|---|---|---|
| **Deterministic** | FactSheet, rule checkers, Aletheia HOLD, Find in Container, Containers | Free | Both | **Built** |
| **Reasoning** | Python/Rust pre-digestion → LLM explanation → structured output | 1 op | Online (Semisonic) | **Built** (reason panel; LLM escalation gated) |
| **Construct** | Workspace where output becomes a manipulable, FactSheet-bound artifact | 1 op generate; free iterate within verified bounds | Both (local-first) | **Missing** |

Metaphor: browser = skeleton; deterministic = nervous system; reasoning = voice; **Construct = hands**.

## Product framing (corrected)

- **Not** “better chatbot vs ChatGPT.”
- **ChatGPT / Claude / Gemini / Grok** serve the **Chatter** (“write a poem / summarize / weather”).
- **ASX** serves the **Researcher** (“12 sources, timeline, contradiction across them”).
- The **churner** is the researcher who hit mid-project token walls / partial-charge / 5-hour lockouts and needs a verification domain, not another chat.
- **Container is the product**; the browser is the shell; chat is one interface into the Container (alongside Find, FactSheet, Construct canvas, patterns, contradiction report).
- Competitors’ “Projects / Notebook / Artifact / Canvas / Work / Grok Bot” are folders, screenshots, executors, or remote VMs — **none** put a verification layer on the artifact. ASX Construct’s source of truth is the **FactSheet**, not the LLM’s prose.

## Domain-agnostic Container

Same architecture; different deterministic checkers per domain (legal, code, storytelling, research, finance). Ops model and Aletheia HOLD stay the same. Model-independent; domain-configurable.

## Construct vs Claude Artifact / Gemini Canvas

| | Theirs | ASX Construct |
|---|---|---|
| Source of truth | LLM output | FactSheet |
| Edit | Free-form; unchecked | Validated against FactSheet |
| Wrong claims | Possible; nothing catches | Source-tagged; missing source → HOLD |
| Iteration | Tokens every edit | Free inside verified bounds |
| Persistence | Their cloud | User GitHub + local |
| Offline | No | Yes (local render + local FactSheet + local validate) |

Capability metaphors (lock vocabulary, not brand copy): Berserker Suit / Spawn Cape = extend reach without abandoning verification; Matrix Construct = representation of existing verified data, not fabrication.

## Build ingredients (when unparked)

1. **Sandboxed WebKitWebView in a GTK panel** — canvas only (no navigate, no external pages). Exception to “no second WebView” for chrome panels; this is a render surface, not a browser tab.
2. **Construct schema (JSON)** — `{ type: timeline|document|diagram|dashboard|code, elements: [{ id, content, source_ref, confidence }], layout, … }`.
3. **Validation hook** — every modification checked against FactSheet; contradiction → flag; missing source → HOLD (Aletheia). Prefer Rust/`asx-fact` path first; bridge only if needed.
4. **Export** — PDF / HTML / Markdown / `.zip` for code (deterministic, free).
5. **GitHub sync** — Construct JSON in user’s repo (versioned, restorable). Free (`git`).

## Op model

| Action | Cost |
|---|---|
| Generate Construct from FactSheet (LLM) | 1 op |
| Edit within verified bounds (move, reorder, note, highlight) | Free |
| New element needing LLM reasoning | 1 op |
| Export | Free |
| Sync to GitHub | Free |
| “What if?” vs FactSheet | Free |
| Full regenerate | 1 op |

## Suggested first Construct type (when scaffold starts)

**Timeline** — strongest fit for legal/research Containers already using FactSheet dates; amber gaps for missing sworn/source entries; click → FactSheet ref.

## Explicit non-goals this lock

- Do not implement Construct UI/code until Alice greenlights scaffold.
- Do not enable `FEATURE_SUMMARIZE` as a side door.
- Do not treat Construct as a second browser or unrestricted WebView.
- Do not store Construct truth in embeddings / vector DB — FactSheet + Construct JSON are the store.

## Related shipped pieces

- Deterministic reason: `2026-11-29-asx-deterministic-reason-pipeline.md`
- Find in Container (attention-boundary search): `2026-11-29-asx-find-in-container.md`
- Container = Form Save/Load: `2026-11-29-asx-container-as-vb6-form.md`
