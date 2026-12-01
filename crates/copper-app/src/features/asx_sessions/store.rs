//! Saved-container files on disk (compat path: sessions/).
//!
//! A file is a full **Form** snapshot (VB6 container): property bag + child tabs.

use crate::features::asx_safety::config_dir;
use crate::shell::Shell;
use copper_core::session::SpaceTheme;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamedSession {
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub revision: u64,
    pub created: String,
    pub modified: String,
    /// Container name at save time (informational / legacy).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    /// Auto-close minutes; null/absent = never.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_close_minutes: Option<u32>,
    /// Form property bag (colour, icon, cookies, Incognito, VPN, ledger, …).
    #[serde(default)]
    pub form: ContainerForm,
    pub tabs: Vec<SessionTab>,
}

/// Properties of the container Form (everything except child tabs).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContainerForm {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hue: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub incognito: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vpn_enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<SpaceTheme>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ledger_root: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ops_ceiling: Option<u32>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTab {
    pub url: String,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default)]
    pub pinned: bool,
}

pub fn sessions_dir() -> PathBuf {
    config_dir().join("sessions")
}

pub fn ensure_dir() -> std::io::Result<()> {
    std::fs::create_dir_all(sessions_dir())
}

pub fn slugify(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else if c.is_whitespace() || c == '-' || c == '_' {
                '-'
            } else {
                '\0'
            }
        })
        .filter(|c| *c != '\0')
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let s = s.trim_matches('-').to_string();
    let s = if s.is_empty() {
        "container".into()
    } else {
        s
    };
    s.chars().take(60).collect()
}

fn now_stamp() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}

fn path_for(slug: &str) -> PathBuf {
    sessions_dir().join(format!("{slug}.json"))
}

/// Stable filesystem slug for an autosaved container (space UUID, lowercased).
pub fn autosave_slug(space_id: &str) -> String {
    space_id.trim().to_ascii_lowercase()
}

/// Snapshot one container Form (property bag + child tabs) by space id.
/// Empty tabs are allowed — a new container still persists its properties.
/// Skips private / per-tab-incognito tabs; Form-level Incognito is kept on `form`.
pub fn from_shell_space(shell: &Shell, space_id: &str) -> Option<NamedSession> {
    let b = shell.browser();
    let space = b.spaces().find(|s| s.id == space_id)?.clone();
    let form = ContainerForm {
        hue: space.hue,
        icon: space.icon.clone(),
        profile: space.profile.clone(),
        incognito: space.incognito,
        vpn_enabled: space.vpn_enabled,
        theme: space.theme.clone(),
        ledger_root: (!space.ledger_root.is_empty()).then(|| space.ledger_root.clone()),
        ops_ceiling: Some(space.ops_ceiling),
        extra: space.extra.clone(),
    };
    let mut tabs = Vec::new();
    // Form-level Incognito forces tabs Private; still include those URLs.
    // Per-tab private/incognito outside an Incognito container stay out.
    let include_tab = |private: bool, incognito: bool| -> bool {
        space.incognito || !(private || incognito)
    };
    for t in b.row(space.id.as_str()) {
        if !include_tab(t.private, t.incognito) {
            continue;
        }
        if t.url.is_empty() || t.url == "about:blank" {
            continue;
        }
        tabs.push(SessionTab {
            url: t.url.clone(),
            title: t.title.clone(),
            group: t.group.clone(),
            pinned: t.is_pinned(),
        });
    }
    for t in b.pins() {
        if !include_tab(t.private, t.incognito) {
            continue;
        }
        if t.url.is_empty() || t.url == "about:blank" {
            continue;
        }
        if tabs.iter().any(|x| x.url == t.url) {
            continue;
        }
        tabs.push(SessionTab {
            url: t.url.clone(),
            title: t.title.clone(),
            group: t.group.clone(),
            pinned: true,
        });
    }
    let slug = autosave_slug(&space.id);
    let stamp = now_stamp();
    // Preserve created + bump revision when updating an existing autosave.
    let (created, revision) = match load(&slug) {
        Ok(prev) => (prev.created, prev.revision.saturating_add(1).max(2)),
        Err(_) => (stamp.clone(), 2),
    };
    Some(NamedSession {
        name: space.name.clone(),
        slug,
        revision,
        created,
        modified: stamp,
        container: Some(space.name.clone()),
        auto_close_minutes: None,
        form,
        tabs,
    })
}

/// Snapshot the current container Form (property bag + child tabs).
/// Skips private / per-tab-incognito tabs; Form-level Incognito is kept on `form`.
pub fn from_shell(shell: &Shell, name: &str) -> NamedSession {
    let id = shell.browser().current_space_id().to_string();
    if let Some(mut s) = from_shell_space(shell, &id) {
        // Manual / named save keeps a human slug from the chosen name.
        s.name = name.to_string();
        s.slug = slugify(name);
        return s;
    }
    // Fallback if space vanished mid-call (should not happen).
    let stamp = now_stamp();
    NamedSession {
        name: name.to_string(),
        slug: slugify(name),
        revision: 2,
        created: stamp.clone(),
        modified: stamp,
        container: None,
        auto_close_minutes: None,
        form: ContainerForm::default(),
        tabs: Vec::new(),
    }
}

/// Silently persist one container under `sessions/{space-id}.json`.
pub fn autosave_space(shell: &Shell, space_id: &str) -> std::io::Result<PathBuf> {
    let session = from_shell_space(shell, space_id).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "container not found")
    })?;
    save(&session)
}

/// Silently persist every open container (including brand-new / empty Forms).
pub fn autosave_all(shell: &Shell) {
    let ids: Vec<String> = shell
        .browser()
        .spaces()
        .map(|s| s.id.clone())
        .collect();
    for id in ids {
        if let Err(e) = autosave_space(shell, &id) {
            tracing::warn!(space = %id, error = %e, "container autosave failed");
        }
    }
}

/// Drop the autosaved file for a discarded container (by space id).
pub fn delete_autosaved(space_id: &str) {
    let slug = autosave_slug(space_id);
    if let Err(e) = delete(&slug) {
        if e.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(space = %space_id, error = %e, "container autosave delete failed");
        }
    }
}

pub fn save(session: &NamedSession) -> std::io::Result<PathBuf> {
    ensure_dir()?;
    let path = path_for(&session.slug);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_vec_pretty(session).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
    })?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

pub fn load(slug: &str) -> std::io::Result<NamedSession> {
    let raw = std::fs::read_to_string(path_for(slug))?;
    serde_json::from_str(&raw).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

pub fn delete(slug: &str) -> std::io::Result<()> {
    std::fs::remove_file(path_for(slug))
}

pub fn list() -> Vec<NamedSession> {
    let Ok(entries) = std::fs::read_dir(sessions_dir()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for e in entries.flatten() {
        let path = e.path();
        if path.extension().and_then(|x| x.to_str()) != Some("json") {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(&path)
            && let Ok(s) = serde_json::from_str::<NamedSession>(&raw)
        {
            out.push(s);
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}

pub fn normalize_url(url: &str) -> String {
    let mut u = url.trim().to_lowercase();
    if let Some(rest) = u.strip_prefix("https://") {
        u = rest.to_string();
    } else if let Some(rest) = u.strip_prefix("http://") {
        u = rest.to_string();
    }
    if let Some(rest) = u.strip_prefix("www.") {
        u = rest.to_string();
    }
    while u.ends_with('/') {
        u.pop();
    }
    u
}

pub fn export_to(session: &NamedSession, dest: &Path) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(session).map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
    })?;
    std::fs::write(dest, json)
}

pub fn import_from(path: &Path) -> std::io::Result<NamedSession> {
    let raw = std::fs::read_to_string(path)?;
    let mut s: NamedSession = serde_json::from_str(&raw)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    s.slug = slugify(&s.name);
    s.modified = now_stamp();
    s.revision = s.revision.saturating_add(1);
    save(&s)?;
    Ok(s)
}

/// Load a `.json` session from any path without writing into `sessions/`.
/// Accepts [`NamedSession`] or WorkingSession-shaped crash/autosave files.
pub fn load_any(path: &Path) -> std::io::Result<NamedSession> {
    let raw = std::fs::read_to_string(path)?;
    if let Ok(s) = serde_json::from_str::<NamedSession>(&raw) {
        return Ok(s);
    }
    // WorkingSession / default.json shape from asx_safety::auto_save.
    #[derive(Deserialize)]
    struct WorkingFile {
        #[serde(default)]
        saved_at: String,
        #[serde(default)]
        containers: Vec<WorkingContainer>,
    }
    #[derive(Deserialize)]
    struct WorkingContainer {
        #[serde(default)]
        name: String,
        tabs: Vec<WorkingTab>,
    }
    #[derive(Deserialize)]
    struct WorkingTab {
        url: String,
        #[serde(default)]
        title: String,
        #[serde(default)]
        group: Option<String>,
        #[serde(default)]
        pinned: bool,
    }
    let w: WorkingFile = serde_json::from_str(&raw)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let mut tabs = Vec::new();
    let mut name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Autosave")
        .to_string();
    for c in w.containers {
        if !c.name.is_empty() && (name == "default" || name == "working-session") {
            name = c.name.clone();
        }
        for t in c.tabs {
            tabs.push(SessionTab {
                url: t.url,
                title: t.title,
                group: t.group,
                pinned: t.pinned,
            });
        }
    }
    if tabs.is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "session file has no tabs",
        ));
    }
    let stamp = if w.saved_at.is_empty() {
        now_stamp()
    } else {
        w.saved_at
    };
    Ok(NamedSession {
        name,
        slug: slugify(
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("autosave"),
        ),
        revision: 1,
        created: stamp.clone(),
        modified: stamp,
        container: None,
        auto_close_minutes: None,
        form: ContainerForm::default(),
        tabs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn load_any_named_and_working() {
        let dir = tempfile_dir();
        let named = dir.join("named.json");
        let session = NamedSession {
            name: "ChatGPT Research".into(),
            slug: "chatgpt-research".into(),
            revision: 1,
            created: "1".into(),
            modified: "2".into(),
            container: None,
            auto_close_minutes: None,
            form: ContainerForm {
                hue: Some(0.73),
                incognito: false,
                vpn_enabled: true,
                ..Default::default()
            },
            tabs: vec![SessionTab {
                url: "https://example.com/a".into(),
                title: "A".into(),
                group: Some("g1".into()),
                pinned: false,
            }],
        };
        std::fs::write(&named, serde_json::to_vec_pretty(&session).unwrap()).unwrap();
        let got = load_any(&named).unwrap();
        assert_eq!(got.name, "ChatGPT Research");
        assert_eq!(got.tabs.len(), 1);
        assert_eq!(got.tabs[0].group.as_deref(), Some("g1"));
        assert_eq!(got.form.hue, Some(0.73));
        assert!(got.form.vpn_enabled);

        let working = dir.join("default.json");
        let raw = r#"{
            "saved_at": "99",
            "clean_shutdown": false,
            "containers": [{
                "name": "Main",
                "id": "x",
                "auto_save_enabled": true,
                "tabs": [
                    {"url": "https://example.com/b", "title": "B", "pinned": true}
                ]
            }]
        }"#;
        std::fs::write(&working, raw).unwrap();
        let got = load_any(&working).unwrap();
        assert_eq!(got.tabs.len(), 1);
        assert!(got.tabs[0].pinned);
        assert_eq!(got.tabs[0].url, "https://example.com/b");
    }

    fn tempfile_dir() -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!(
            "asx-session-test-{}",
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn slugify_basic() {
        assert_eq!(slugify("ChatGPT Research"), "chatgpt-research");
        let _ = std::io::sink().write(b"");
    }

    #[test]
    fn autosave_slug_lowercases_uuid() {
        assert_eq!(
            autosave_slug("A1B2C3D4-E5F6-7890-ABCD-EF1234567890"),
            "a1b2c3d4-e5f6-7890-abcd-ef1234567890"
        );
    }
}
