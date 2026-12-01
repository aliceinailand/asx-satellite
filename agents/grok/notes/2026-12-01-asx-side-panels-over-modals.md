# 2026-12-01 — Side panels over modals (0.8.4)

## Preference (Alice)
- Prefer **side panel** (Find in Container / Search All Tabs pattern) for tools and large text.
- **Modal** only for confirmation + notifications/toasts.
- Notes need a much larger textarea → side panel.

## Done
- `asx_notes`: Tab Notes + Container Note → `register_panel` (`notes`, `container-note`); full-height TextView + Save.
- `asx_text_panel`: shared read-only viewer (`text-viewer`) with Copy + optional action.
- Migrated to text panel: Crash Report View, Deep Thought Brief result, Content `show_text_dialog`.
- Consent/VPN/delete confirms stay AlertDialog.

## Still modal (follow-up)
- Extract Links checklist (`asx_links`)
- Reading Mode / Screenshot / Star·RL Read (WebView viewers)
- Session save/load pickers
- Deep Thought *question* entry (short; result is panel)

## Verify
- Restart → Notes / Container Note open beside the page, not a centered dialog.
- Face **0.8.4**.
