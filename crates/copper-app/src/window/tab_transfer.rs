//! Cross-window (cross-process) tab move payload.
//!
//! Drag STRING format: `asx-tab-v1:` + JSON `{id,url,title,pid}`.
//! Bare TabId UUIDs remain valid for same-window reorder.

use copper_core::TabId;
use serde::{Deserialize, Serialize};

pub const PREFIX: &str = "asx-tab-v1:";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Transfer {
    pub id: String,
    pub url: String,
    pub title: String,
    pub pid: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropKind {
    /// Tab exists in this process — reorder / pin / group as today.
    Reorder(TabId),
    /// Foreign window — open URL here.
    Import { url: String, title: String },
    Ignore,
}

/// Whether `url` is worth sending to another window.
pub fn movable_url(url: &str) -> bool {
    let u = url.trim();
    if u.is_empty() {
        return false;
    }
    let lower = u.to_ascii_lowercase();
    if lower == "about:blank" || lower == "about:newtab" {
        return false;
    }
    // Internal chrome schemes stay local.
    if lower.starts_with("copper:") || lower.starts_with("about:") {
        return false;
    }
    true
}

pub fn encode(id: &TabId, url: &str, title: &str, pid: u32) -> Option<String> {
    if !movable_url(url) {
        return None;
    }
    let t = Transfer {
        id: id.0.clone(),
        url: url.to_string(),
        title: title.to_string(),
        pid,
    };
    let json = serde_json::to_string(&t).ok()?;
    Some(format!("{PREFIX}{json}"))
}

pub fn decode(s: &str) -> Option<Transfer> {
    let rest = s.strip_prefix(PREFIX)?;
    serde_json::from_str(rest).ok()
}

/// Decide what a STRING drop means in this process.
/// `local_has` is true when `browser.tab(id)` exists here.
pub fn resolve_drop(payload: &str, local_has: impl Fn(&TabId) -> bool) -> DropKind {
    if payload.starts_with("space:") {
        return DropKind::Ignore;
    }
    if let Some(t) = decode(payload) {
        let id = TabId(t.id.clone());
        if local_has(&id) {
            return DropKind::Reorder(id);
        }
        if movable_url(&t.url) {
            return DropKind::Import {
                url: t.url,
                title: t.title,
            };
        }
        return DropKind::Ignore;
    }
    // Legacy bare TabId.
    let id = TabId(payload.to_string());
    if local_has(&id) {
        DropKind::Reorder(id)
    } else {
        DropKind::Ignore
    }
}

/// Extract TabId for same-window paths that still need an id string
/// (sidedrop, etc.). Foreign imports return None.
pub fn local_tab_id(payload: &str, local_has: impl Fn(&TabId) -> bool) -> Option<TabId> {
    match resolve_drop(payload, local_has) {
        DropKind::Reorder(id) => Some(id),
        _ => None,
    }
}

/// Open a foreign transfer into this shell (foreground).
pub fn import_into(shell: &crate::shell::Shell, url: &str, title: &str) -> TabId {
    shell.open(
        url,
        crate::shell::OpenTab {
            title: title.to_string(),
            foreground: true,
            ..Default::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_decode_roundtrip() {
        let id = TabId("abc-123".into());
        let s = encode(&id, "https://example.com/", "Example", 42).unwrap();
        assert!(s.starts_with(PREFIX));
        let t = decode(&s).unwrap();
        assert_eq!(t.id, "abc-123");
        assert_eq!(t.url, "https://example.com/");
        assert_eq!(t.title, "Example");
        assert_eq!(t.pid, 42);
    }

    #[test]
    fn blank_not_encoded() {
        let id = TabId("x".into());
        assert!(encode(&id, "about:blank", "", 1).is_none());
        assert!(encode(&id, "", "", 1).is_none());
        assert!(encode(&id, "copper://canvas/personal", "", 1).is_none());
    }

    #[test]
    fn resolve_local_reorder_from_transfer() {
        let id = TabId("local".into());
        let s = encode(&id, "https://a.test/", "A", 9).unwrap();
        let kind = resolve_drop(&s, |t| t.0 == "local");
        assert_eq!(kind, DropKind::Reorder(id));
    }

    #[test]
    fn resolve_foreign_import() {
        let id = TabId("foreign".into());
        let s = encode(&id, "https://b.test/", "B", 99).unwrap();
        let kind = resolve_drop(&s, |_| false);
        assert_eq!(
            kind,
            DropKind::Import {
                url: "https://b.test/".into(),
                title: "B".into(),
            }
        );
    }

    #[test]
    fn resolve_legacy_bare_id() {
        let kind = resolve_drop("bare-uuid", |t| t.0 == "bare-uuid");
        assert_eq!(kind, DropKind::Reorder(TabId("bare-uuid".into())));
        assert_eq!(resolve_drop("missing", |_| false), DropKind::Ignore);
    }

    #[test]
    fn resolve_space_ignored() {
        assert_eq!(
            resolve_drop("space:abc", |_| true),
            DropKind::Ignore
        );
    }
}
