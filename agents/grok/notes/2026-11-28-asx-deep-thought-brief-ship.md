# Ship: Deep Thought Brief (form 42) — 2026-11-28

## From consultation → feature
Consultation: `agents/grok/notes/2026-11-28-brave-ai-browsing-evolution-consult.md`  
Chose novel idea **#1 Deep Thought Brief** (Brave multi-tab / citation / privacy trajectory; deterministic pre-LLM).

## What shipped
- Module: `crates/copper-app/src/features/asx_deep_thought/`
  - `compose.rs` — pure `compose_brief(question, inputs) → DeepThoughtBrief` (form `"42"`)
  - `mod.rs` — persist JSON+MD under `~/.config/asx-satellite/deep-thought/`, palette **Deep Thought Brief…** (`Ctrl+Shift+B`; not Ctrl+Shift+D — that pins the tab)
- Feature flag: `features.deep_thought` (default ON)
- Skips Incognito/private; pulls tab notes when present
- Artifact fields: ordered evidence E1…En, connections, open_variables, deterministic `answer_body` markdown, stats
- `FEATURE_SUMMARIZE` remains default OFF

## How to use
1. Open research tabs (optional notes via Note…)
2. Command palette → **Deep Thought Brief…** (or Ctrl+Shift+B)
3. Enter question → Compose → view/copy markdown; files under `deep-thought/`

## Tests
`cargo test -p copper-app --lib features::asx_deep_thought::compose::tests`
