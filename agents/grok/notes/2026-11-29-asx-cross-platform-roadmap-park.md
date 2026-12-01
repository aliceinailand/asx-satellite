# Cross-platform roadmap — PARKED (2026-11-29)

**Status:** Later roadmap only. **Do not implement** in the current Linux GTK4/WebKitGTK Satellite lane. Alice: keep for later; personal review of Features 21–24 and Linux ship come first.

## One architectural seed (when Phase 1 / core touch happens)

Introduce a `Platform` trait so OS calls are not hard-wired into core:

- `config_dir`, `network_state` / subscribe, `process_rss`, `system_memory`, `speak` / `stop_speaking` / `available_voices`

Core modules call the trait; `shell/linux` (then macos/windows/…) implement it. Putting the trait in early makes later ports “fill the same shape,” not a core rewrite.

## Stack map (research lock)

| Layer | Linux (now) | Windows | macOS | Android | iOS |
|-------|-------------|---------|-------|---------|-----|
| WebView | WebKitGTK | WebView2 via `wry` | WKWebView via `wry` | Android WebView | WKWebView |
| Window | GTK4 / `tao` | Win32/WinUI3 / `tao` | AppKit / `tao` | NDK / `tao` | UIKit / `tao` |
| Network | NM D-Bus | Win32 net APIs | SCNetwork / NWPath | ConnectivityManager | NWPathMonitor |
| Memory | `/proc` | PROCESS_MEMORY_COUNTERS | Mach `task_info` | ActivityManager | `task_info` |
| TTS | espeak-ng / spd-say → prefer `espeak-ng-rs` for portability | same or SAPI5 | same or AVSpeech | same or TextToSpeech | same or AVSpeech |
| Config | `~/.config/asx-satellite/` | `%APPDATA%/asx-satellite/` | `~/Library/Application Support/asx-satellite/` | app dir | sandbox |

Linux-only: Flatpak / Proton profiles — skip on other OS.

## What stays shared (~80%)

Pure Rust / JSON / HTTP / JS-eval-via-engine: sessions, activity, hibernation, notes, search-all-tabs, export, page tools, properties, bridge client, complexity, scheduler, settings, feature flags, incognito, alerts, blocks, page watch, feeds, summarize, screenshot, reading mode, accessibility CSS. No GTK in those modules.

## What is per-platform (shell)

UI widgets, network monitor, memory stats, TTS backend wiring, config paths, Flatpak/Proton (Linux only). UI is the expensive/different part (GTK ≠ WinUI ≠ SwiftUI ≠ Compose); logic/state/events stay the same shape.

## Phased distribution (do not reorder without Alice)

1. **Now — Linux** GTK4/WebKitGTK: finish and ship.
2. **Next — macOS** WKWebView + AppKit (same WebKit family).
3. **Then — Windows** WebView2 + WinUI 3.
4. **Later — Android** WebView + Compose (different multi-tab metaphor).
5. **Last — iOS** WKWebView + SwiftUI; App Store policy: frame as research/reading tool, not a general browser (guideline 2.5.5 class).

## Cost reframe (agent time)

Platform trait impls ≈ API translation. UI shells ≈ same layout/state, different widgets. Core ≈ zero per OS. Rough order: weekend-of-agent per desktop OS after Linux + trait; mobile larger and last.

## Explicit do-not

- Do not migrate current Satellite to `wry`/`tao` this lane.
- Do not add macOS/Windows/Android/iOS shells now.
- Do not block Features 21–24 or front-menu polish on this.
- Do not treat Proton/Flatpak as cross-platform requirements.

## When to reopen

After Linux end-to-end ship (and Alice personal review of 21–24). First concrete reopen step: sketch `core/platform.rs` + Linux impl behind existing connectivity/TTS/path call sites — still optional until Alice says start.
