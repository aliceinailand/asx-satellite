# ASX Satellite — Session State

## Current version
0.8.21

## Shipped this session
- Single instance + TTS pause + Piper ESPEAK_DATA_PATH (0.8.15)
- Search pack → Construct + Brave Search (0.8.16–0.8.19)
- Piper British female default Cori + voice picker (0.8.20)
- Read to Me speed picker; default **1.25×**; WAF auto toast removed (0.8.21)

## In progress / next
- **Agent rebrand (full path):** Alison Scorpion non-removable default; drop Claude opus/sonnet/haiku mapping; `agent.json` LLM endpoint; Settings › Agent; multi-agent registry scaffold
- Paste Brave API key in Settings › Agents › Brave Search
- Full Construct FactSheet canvas (parked)

## Decisions made
- Default TTS = Cori `en_GB-cori-medium` at **1.25×**
- WAF auto “Open in Satellite?” toast removed (Satellite-as-default loop)
- Agent: only external dep is LLM endpoint; MCP is internal `:4123`
- Do **not** add a copper-agent crate

## Key paths
- `crates/copper-app/src/features/asx_tts.rs` — voice + speed
- `crates/copper-app/src/features/asx_waf.rs` — manual system browser only
- `crates/copper-app/src/agents/` · Intelligence · `copper-addon://copper.agent/`
- Binary `~/.local/bin/asx-satellite`
