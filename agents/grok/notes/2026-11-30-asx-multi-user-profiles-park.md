# Multi-user local profiles — DESIGN PARK (2026-11-30)

Alice + Brave design for `users/{id}/` data roots, argon2 PIN, profile picker,
`Session { data_root }`, Switch User, one-time Default migration.

**Not coded this turn.** Session Stats ships first under the single-user path
`~/.local/share/asx-satellite/`. When greenlit: UserManager + picker, then
thread `&Session` through offline / reading-list / stats / waf / config I/O.
No network accounts. Cap isolation per user.
