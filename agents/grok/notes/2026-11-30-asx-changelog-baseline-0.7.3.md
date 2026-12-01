# Changelog baseline 0.7.3 (Option 4) — 2026-11-30

## Decision
Alice rejected commit-count face versions (`0.0.85`) and a `0.0.0` + current
pair. **Option 4:** one monolithic `changelogs/0.7.3.md` = everything from
scratch to now. Future releases add **delta-only** files (e..g. `0.8.0.md`);
`0.7.3.md` stays unchanged as the comprehensive baseline.

## Why not commit-count
Version numbers are intentional declarations. Coupling face to GitHub revision
count breaks on rebase/squash/force-push and means nothing to users.

## Done
- Removed `changelogs/0.0.85.md`
- Added `changelogs/0.7.3.md` (full inventory; parked Offline / multi-user called out)
- `copper-app` version → `0.7.3`
- About Changelog description: intentional semver / 0.7.3 baseline
- Supersedes `2026-11-30-asx-changelog-monolithic-0.0.85.md`

## Next release shape
```
changelogs/
├── 0.7.3.md   ← historical baseline (unchanged)
└── 0.8.0.md   ← delta only
```

## Install
`~/.local/bin/asx-satellite` — **Restart**. `--version` → `Alison Scorpion Satellite 0.7.3`.
