//! Page dark mode (Dark Reader–class): CSS invert filter, global + per-host.
//! Path: `~/.config/asx-satellite/dark_reader.json`

use crate::actions::{Command, register_action, register_command};
use crate::features::asx_safety;
use crate::shell::Shell;
use copper_core::settings::keys;
use copper_core::TabId;
use copper_engine::{Frames, PageView, StyleLevel, StyleSheetId, UserStyleSheet};
use copper_engine_webkitgtk::WebKitPage;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use url::Url;

const FILE: &str = "dark_reader.json";

/// Classic invert trick; media/images flipped back so photos look normal.
const DARK_CSS: &str = r#"
html {
  background-color: #111 !important;
  filter: invert(1) hue-rotate(180deg) !important;
}
img, video, picture, canvas, svg, embed, object, iframe,
[style*="background-image"] {
  filter: invert(1) hue-rotate(180deg) !important;
}
"#;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Store {
    /// When true, all sites are dark unless listed in `off`.
    #[serde(default)]
    global: bool,
    /// Hosts forced dark when global is false.
    #[serde(default)]
    on: Vec<String>,
    /// Hosts forced light when global is true.
    #[serde(default)]
    off: Vec<String>,
}

thread_local! {
    static SHEETS: RefCell<HashMap<String, StyleSheetId>> = RefCell::new(HashMap::new());
}

fn path() -> PathBuf {
    asx_safety::config_dir().join(FILE)
}

fn load() -> Store {
    std::fs::read(path())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(s: &Store) {
    let dir = asx_safety::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(b) = serde_json::to_vec_pretty(s) {
        let tmp = dir.join("dark_reader.json.tmp");
        if std::fs::write(&tmp, b).is_ok() {
            let _ = std::fs::rename(tmp, path());
        }
    }
}

fn host_of(url: &str) -> Option<String> {
    let u = Url::parse(url).ok()?;
    if u.scheme() != "http" && u.scheme() != "https" {
        return None;
    }
    u.host_str().map(|h| h.to_ascii_lowercase())
}

fn wants_dark(store: &Store, host: &str) -> bool {
    if store.global {
        !store.off.iter().any(|h| h == host)
    } else {
        store.on.iter().any(|h| h == host)
    }
}

fn sheet() -> UserStyleSheet {
    UserStyleSheet::new(DARK_CSS)
        .frames(Frames::TopOnly)
        .level(StyleLevel::User)
}

pub fn register(shell: &Shell) {
    if !asx_safety::feature_on(shell, keys::FEATURE_DARK_READER) {
        return;
    }
    register_action(shell, "dark-reader-toggle-site", &["<Control><Alt>d"], toggle_site);
    register_action(shell, "dark-reader-toggle-global", &[], toggle_global);
    register_command(
        shell,
        Command::new(
            "dark-reader-toggle-site",
            "Dark Mode",
            "weather-clear-night-symbolic",
            toggle_site,
        )
        .shortcut("Ctrl+Alt+D")
        .when(|s| s.active_id().is_some()),
    );
    register_command(
        shell,
        Command::new(
            "dark-reader-toggle-global",
            "Toggle Dark Mode Everywhere",
            "weather-clear-night-symbolic",
            toggle_global,
        ),
    );
    // Page right-click owns "Dark Mode" / "Default Mode"; skip prime-menu dump.
}

/// Menu label for the active tab: "Default Mode" when dark is on, else "Dark Mode".
pub fn menu_label_for_active(shell: &Shell) -> &'static str {
    if active_wants_dark(shell) {
        "Default Mode"
    } else {
        "Dark Mode"
    }
}

/// Menu label for a specific tab id.
pub fn menu_label_for_tab(shell: &Shell, id: &TabId) -> &'static str {
    if tab_wants_dark(shell, id) {
        "Default Mode"
    } else {
        "Dark Mode"
    }
}

fn active_wants_dark(shell: &Shell) -> bool {
    let Some(id) = shell.active_id() else {
        return false;
    };
    tab_wants_dark(shell, &id)
}

fn tab_wants_dark(shell: &Shell, id: &TabId) -> bool {
    let browser = shell.browser();
    let Some(tab) = browser.tab(id) else {
        return false;
    };
    let Some(host) = host_of(&tab.url) else {
        return false;
    };
    wants_dark(&load(), &host)
}

pub fn dress(shell: &Shell, id: &TabId, page: &WebKitPage) {
    if !asx_safety::feature_on(shell, keys::FEATURE_DARK_READER) {
        return;
    }
    apply(shell, id, page);
}

pub fn on_navigated(shell: &Shell, id: &TabId) {
    if !asx_safety::feature_on(shell, keys::FEATURE_DARK_READER) {
        return;
    }
    let Some(page) = shell.page(id) else { return };
    apply(shell, id, &page);
}

fn apply(shell: &Shell, id: &TabId, page: &impl PageView) {
    let page_key = format!("{}", page.page_id());
    // Drop previous sheet for this page.
    SHEETS.with(|m| {
        if let Some(sid) = m.borrow_mut().remove(&page_key) {
            let _ = page.remove_user_style_sheet(sid);
        }
    });
    let browser = shell.browser();
    let Some(tab) = browser.tab(id) else { return };
    let Some(host) = host_of(&tab.url) else { return };
    let store = load();
    if !wants_dark(&store, &host) {
        return;
    }
    let sid = page.add_user_style_sheet(&sheet());
    SHEETS.with(|m| {
        m.borrow_mut().insert(page_key, sid);
    });
}

pub fn toggle_site(shell: &Shell) {
    let Some(id) = shell.active_id() else { return };
    let Some(tab) = shell.browser().tab(&id).cloned() else { return };
    let Some(host) = host_of(&tab.url) else {
        shell.toast("Dark mode needs an http(s) page");
        return;
    };
    let mut store = load();
    let now_dark = wants_dark(&store, &host);
    if store.global {
        if now_dark {
            if !store.off.iter().any(|h| h == &host) {
                store.off.push(host.clone());
            }
            store.on.retain(|h| h != &host);
        } else {
            store.off.retain(|h| h != &host);
        }
    } else if now_dark {
        store.on.retain(|h| h != &host);
    } else {
        store.on.push(host.clone());
    }
    save(&store);
    refresh_all(shell);
    shell.toast(if wants_dark(&store, &host) {
        "Dark Mode"
    } else {
        "Default Mode"
    });
}

fn toggle_global(shell: &Shell) {
    let mut store = load();
    store.global = !store.global;
    save(&store);
    refresh_all(shell);
    shell.toast(if store.global {
        "Dark mode on for all sites"
    } else {
        "Dark mode off globally (per-site list kept)"
    });
}

fn refresh_all(shell: &Shell) {
    let pages: Vec<(TabId, WebKitPage)> = shell
        .pages_map()
        .borrow()
        .iter()
        .map(|(id, slot)| (id.clone(), slot.page.clone()))
        .collect();
    for (id, page) in pages {
        apply(shell, &id, &page);
    }
}
