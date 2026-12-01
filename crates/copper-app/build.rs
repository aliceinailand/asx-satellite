//! Embed `changelogs/*.md` into the binary at compile time.
//!
//! Generates `$OUT_DIR/changelog_data.rs` with a `CHANGELOG` slice sorted
//! newest-first. Missing/empty `changelogs/` → empty slice (build still succeeds).

use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let changelog_dir = manifest.join("changelogs");
    println!("cargo:rerun-if-changed=changelogs");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("changelog_data.rs");

    let mut entries: Vec<(SemVer, String, String, String)> = Vec::new();
    if changelog_dir.is_dir() {
        if let Ok(rd) = fs::read_dir(&changelog_dir) {
            for ent in rd.flatten() {
                let path = ent.path();
                if path.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                let Ok(raw) = fs::read_to_string(&path) else {
                    continue;
                };
                let Some((ver, date)) = parse_header(&raw) else {
                    eprintln!(
                        "cargo:warning=changelog skip (bad header): {}",
                        path.display()
                    );
                    continue;
                };
                let Some(sem) = SemVer::parse(&ver) else {
                    eprintln!(
                        "cargo:warning=changelog skip (bad version): {}",
                        path.display()
                    );
                    continue;
                };
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                // Prefer filename version when it parses; header version is display.
                let _ = stem;
                entries.push((sem, ver, date, path.display().to_string()));
            }
        }
    }

    entries.sort_by(|a, b| b.0.cmp(&a.0)); // newest first

    let mut code = String::from(
        r#"/// One embedded changelog entry (build-time).
#[derive(Debug, Clone, Copy)]
pub struct ChangelogEntry {
    pub version: &'static str,
    pub date: &'static str,
    pub body: &'static str,
}

pub static CHANGELOG: &[ChangelogEntry] = &[
"#,
    );

    for (_, ver, date, path) in &entries {
        // Escape for include_str! path string (Windows-safe via forward slash).
        let path_lit = path.replace('\\', "/").replace('"', "\\\"");
        code.push_str(&format!(
            r#"    ChangelogEntry {{
        version: "{ver}",
        date: "{date}",
        body: include_str!("{path_lit}"),
    }},
"#
        ));
    }
    code.push_str("];\n");

    fs::write(&dest, code).expect("write changelog_data.rs");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SemVer {
    major: u32,
    minor: u32,
    patch: u32,
}

impl SemVer {
    fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('v');
        let mut parts = s.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next().unwrap_or("0").parse().ok()?;
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

/// First line: `# v0.2.0 — 2026-12-15` (em dash, en dash, or hyphen).
fn parse_header(raw: &str) -> Option<(String, String)> {
    let first = raw.lines().next()?.trim();
    let rest = first.strip_prefix('#')?.trim();
    let rest = rest.strip_prefix('v').unwrap_or(rest);
    let (ver, date) = rest
        .split_once("—")
        .or_else(|| rest.split_once("–"))
        .or_else(|| rest.split_once(" - "))
        .or_else(|| rest.split_once('-'))?;
    let ver = ver.trim().to_string();
    let date = date.trim().to_string();
    if ver.is_empty() || date.is_empty() {
        return None;
    }
    Some((ver, date))
}
