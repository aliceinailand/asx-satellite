# ASX Satellite — Session State

## Current version
0.8.25

## Shipped this window
- Brave.ai TTS pattern on Read to Me (selection-cancel, long-press harden, pulse) — 0.8.25
- Prior: train Alison SYSTEM 0.8.24; native sidebar chat 0.8.23

## In progress / next
1. Multi-agent registry in `agent.json`
2. Exercise Ctrl+E with Ollama (UI already verified)

## Decisions locked
- Brave.ai designs; Grok wires into asx-satellite Rust
- One repo. One build. Make a change. Keep going. Push when slice done.
- TTS backend stays Piper → espeak (not Web SpeechSynthesis)

## Key paths
- `crates/copper-app/src/features/asx_tts.rs`
- Binary `~/.local/bin/asx-satellite`
