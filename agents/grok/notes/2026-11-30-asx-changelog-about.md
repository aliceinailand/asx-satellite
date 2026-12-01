# About › Changelog + independent 0.7.0 semver (2026-11-30)

## Ask
Settings › About needs a Changelog area. ASX Satellite uses its own 3-digit semver (`0.0.0`), independent of Copper engine crate versions. Embed changelogs at build time.

## Done
### Versioning
- `crates/copper-app/Cargo.toml` → `version = "0.7.0"` (no longer `version.workspace`)
- CLI / About face: `Alison Scorpion Satellite 0.7.0` via `env!("CARGO_PKG_VERSION")`
- Copper workspace crates remain `0.6.4` (engine dependency lineage)

### Build embed
- `crates/copper-app/changelogs/{0.7.0,0.6.4}.md` — first line `# vX.Y.Z — YYYY-MM-DD`
- `build.rs` globs `changelogs/*.md`, sorts SemVer descending, writes `$OUT_DIR/changelog_data.rs` with `include_str!`
- Empty/missing dir → empty `CHANGELOG` slice (build still succeeds)

### About UI
- Settings › About → **Changelog** group under Updates
- Rows: version badge + date; click → `adw::Dialog` with monospace body
- Footer: **Copy** (clipboard) · **Download** (`asxs-changelog-{ver}.md` FileDialog) · **Close**
- Empty state: muted “No changelog entries yet.”

## Install
`~/.local/bin/asx-satellite` — **Restart**. Confirm `--version` prints `0.7.0`, then Settings › About › Changelog.

## Superseded 2026-11-30
Monolithic face **0.0.85** (GitHub `copper-asx` revision count). See
`2026-11-30-asx-changelog-monolithic-0.0.85.md`. Incremental 0.7.x files removed.
