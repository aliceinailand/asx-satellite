# Save for Offline + History/Telemetry/Inactivity/Acquire — DESIGN PARK (2026-11-29)

Alice pasted full implementation prompts. **Not coded this turn.** Chrome polish (search icon, Alison Scorpion rename, group-child indent) shipped separately.

## Save for Offline (custom scheme, no SW)
- Tab menu + toolbar cloud↓ → crawl page+assets → `~/.local/share/asx-satellite/offline/{domain}/`
- Register `asx-offline://` scheme; rewrite HTML URLs; manifest; 500 MB FIFO
- Offline nav redirect + banner; Offline Pages panel; Remove
- Acceptance: example.com save → disconnect → render local → remove → miss

## History / Telemetry / Inactivity / Acquire (one pass when unparked)
1. `container_activity` SQLite + JSONL per Container; History panel (This / All / Stats)
2. Telemetry = layer drop-off from activity (deterministic % / LLM % / HOLD); local only
3. Inactivity sleep (default 5 min): suspend WebViews, optional stop Ollama, moon indicator
4. **Acquire** directory → Container: walkdir, sha256, FMS seal + FIndex, kill-at-source dupes

## Order when greenlit
activity schema → History UI → instrument events → inactivity → Acquire → Stats

## Positioning dumps (same message)
Competitor table (Open Notebook / Gemini / ChatGPT / Claude Projects vs ASX Container), moat notes, Atlas post-mortem, Aletheia triad correction, bacterium/habitat framing — kept as product narrative, not code.
