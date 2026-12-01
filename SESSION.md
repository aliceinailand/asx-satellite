# ASX Satellite — Session State

## Current version
0.8.22

## Shipped this session
- Piper British female Cori + voice picker (0.8.20)
- Read to Me speed default **1.25×**; WAF auto toast removed (0.8.21)
- Alison Scorpion agent / Ollama default `qwen3:8b`; drop Claude tier UI (0.8.22)

## In progress / next
- Multi-agent registry in `agent.json` (add other agents; Alison non-removable)
- Paste Brave API key in Settings › Agents › Brave Search
- Full Construct FactSheet canvas (parked)

## Decisions made
- Default TTS = Cori at **1.25×**
- WAF auto toast removed (Satellite-as-default loop)
- Default LLM = Ollama `http://127.0.0.1:11434` + `qwen3:8b`, empty key OK on loopback
- MCP stays internal `:4123`; only external dep is LLM endpoint
- Agent sidebar already **Alison Scorpion** (`SLOT_NAME`)

## Key paths
- `crates/copper-mcp/src/intelligence.rs` — defaults + local-key readiness
- `crates/copper-app/src/features/settings/intelligence.rs` — free-text Model
- `crates/copper-shell-core/src/chat/` — agent state model string
- `~/.local/share/copper/intelligence.json`
- Binary `~/.local/bin/asx-satellite`
