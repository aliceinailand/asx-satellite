# Binary size breakdown (2026-11-30, face 0.7.5)

Measured: `~/.local/bin/asx-satellite` **47.45 MiB** unstripped / **~36 MiB** stripped.

| Layer | Approx | Notes |
|-------|--------|--------|
| Base (Copper + gtk4/adw/webkit FFI + Rust std/tokio/serde + shell chrome) | ~45–46 MiB | Already there before ASX feature lane |
| ASX feature surface (~50 items) | ~1.5–2.5 MiB | Offline design, RL, stats, spellcheck, summarize, WAF, groups, containers, … |
| **Total ELF** | **~47.5 MiB** | |

Session delta: Stats + Spellcheck + Summarize ≈ **+105 KiB**.

**Standing rule:** features are essentially free on the ELF. Meaningful jumps need a new engine (e.g. Chromium embed), not more Satellite chrome. “~10 MB binary” in older design notes = aspirational packaging talk — not this WebKitGTK build.

System shared libs (not in the ELF): WebKitGTK ~90 MiB, JSC ~31 MiB, GTK4 ~12 MiB. User data grows under `~/.local/share/asx-satellite/` separately.
