# ASX Satellite — Session State

## Current version
0.8.20

## Shipped this session
- Single instance setting + TTS SIGSTOP/SIGCONT pause + Piper ESPEAK_DATA_PATH (0.8.15)
- Search pack → Construct (0.8.16–0.8.18): default-engine SERP tab + Construct hit list
- Brave Search API tool + Settings key + SearchPack prefer Brave (0.8.19)
- Agent loop: use existing agent pane (addons) + Intelligence router / Ollama — not a new crate
- Piper British female default (Cori) + Settings › General voice picker (0.8.20)

## In progress / next
- Paste Brave API key in Settings › Agents › Brave Search (or export BRAVE_SEARCH_API_KEY)
- Exercise agent pane: “search for X and open the top result”
- Full Construct FactSheet canvas (still design-locked / parked)

## Decisions made
- Construct side panel for search hits (not Deep Thought as primary)
- Search always opens Settings-engine tab, then builds pack
- Brave API for structured hits + agent tool; DDG HTML remains fallback (no key)
- Do **not** duplicate Chat into `copper-agent` — copper-shell-core chat + copper-mcp tools already are the agent loop
- Open in System Browser loops when Satellite is default browser
- Default TTS voice = `en_GB-cori-medium` (female British); Settings lists curated en_GB/en_US + any extra installed onnx

## Open questions
- Local Ollama model default for agent pane (qwen3:8b is installed)
- Whether to stream cost footer (searches / tokens) in agent pane

## Key paths
- `crates/copper-mcp/src/brave_search.rs` — API client + `brave_search` tool
- `crates/copper-app/src/features/asx_search_pack.rs` — Construct pack
- `crates/copper-app/src/features/asx_construct.rs` — `show_artifact`
- `crates/copper-app/src/features/asx_tts.rs` — Piper catalog, download, voice picker
- `crates/copper-shell-core/src/chat/` — agent pane loop
- Settings › Agents · Settings › Intelligence · Settings › General › Read to Me voice
- Binary `~/.local/bin/asx-satellite`
- Voices `~/.local/share/piper/voices/` · key `tts.piper_voice`
