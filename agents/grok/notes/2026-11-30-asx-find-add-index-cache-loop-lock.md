# 2026-11-30 — Find → Add → Index → Cache → Loop (design lock)

**Status:** Architecture locked. Conversation cache + term_index scaffold shipped; group_patterns / correction→alison_notes / FMS chunk-delta still scaffold or prior FMS lock.

## Loop (deterministic, ~4ms/msg, 0 LLM)

```
Message → Find (inverted index) → Add/Append → Index (term_index + group_patterns) → Cache (SQLite) → Loop
```

LLM does **one** bounded synthesis step on the retrieved packet. No retrieval, no indexing, no second-guess inside the model call.

## Corrections = metadata, not weights

User correction → append to `alison_notes` / update `group_patterns` centroid (terms + co-occurrence). Next retrieval is correct. No fine-tune. Index *is* memory.

Example lock: "eggs go INTO the pancake batter" logged on the breakfast group → next "pancakes" query retrieves eggs as ingredient context.

## Real-time index (not batch)

Index grows message-by-message so mid-conversation query works. Correction = append, not full rebuild.

## FMS (already locked 2026-11-29; restated once)

- Content-addressed seal (`sha256`); kill-at-source on duplicate H.
- Containers = edges + isolated ASXMD; same seal referenced, notes don't bleed.
- Version = APPEND_VERSION_BYTE_EXACT (delta + parent); chunk-level dedup for near-copies.
- Naive N uploads of one file = N× bytes; FMS = one seal.

## Shipped vs not

| Piece | State |
|---|---|
| Poe conversation cache (bootstrap once / append) | Shipped (`poe_memory`) |
| `messages` + `term_index` + `pattern_log` | Scaffold (`poe_conv_retrieval`) |
| Wire retrieve_relevant as sole LLM context | Not yet (adapter still active window) |
| `group_patterns` + correction→notes | Design; not coded |
| FMS seal / kill-at-source / edges | Prior design lock + thin scaffold |

## Naming (unchanged)

Alison Scorpion Satellite · Containers · Star System (save-for-later).
