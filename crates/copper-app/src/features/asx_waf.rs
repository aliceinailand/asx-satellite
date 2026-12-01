//! WAF / bot-manager challenge detection + optional system-browser escape.
//!
//! WebKitGTK often fails Akamai / Cloudflare bot challenges. Automatic
//! "Open in {default browser}?" toasts are disabled: when Satellite is the
//! desktop default that prompt reopens Satellite and is useless. Manual
//! Tools / palette **Open in System Browser** (Ctrl+Alt+O) remains. Domains
//! can still be remembered via that action (`waf-blocked.json`, max 100).

use crate::actions::{Command, register_action, register_command, register_menu_item};
use crate::features::asx_safety;
use crate::shell::{GtkShell, Shell};
use copper_core::TabId;
use copper_engine_webkitgtk::WebKitPage;
use gtk4 as gtk;
use gtk4::gio;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const FILE_NAME: &str = "waf-blocked.json";
const MAX_ENTRIES: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Store {
    #[serde(default)]
    domains: Vec<String>,
}

fn data_dir() -> PathBuf {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| copper_core::platform::home_dir().map(|h| h.join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        return base.join("asx-satellite");
    }
    #[allow(unreachable_code)]
    {
        asx_safety::config_dir()
    }
}

fn store_path() -> PathBuf {
    data_dir().join(FILE_NAME)
}

fn load() -> Store {
    let Ok(raw) = std::fs::read_to_string(store_path()) else {
        return Store::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save(store: &Store) -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir())?;
    let path = store_path();
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_vec_pretty(store)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

fn domain_of(url: &str) -> Option<String> {
    let parsed = if url.contains("://") {
        url::Url::parse(url).ok()?
    } else {
        url::Url::parse(&format!("https://{url}")).ok()?
    };
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host.is_empty() || host == "localhost" || host.ends_with(".local") {
        return None;
    }
    Some(host)
}

/// Remember a blocked domain (MRU, capped).
pub fn remember_domain(domain: &str) {
    let domain = domain.trim().to_ascii_lowercase();
    if domain.is_empty() {
        return;
    }
    let mut store = load();
    store.domains.retain(|d| d != &domain);
    store.domains.insert(0, domain);
    if store.domains.len() > MAX_ENTRIES {
        store.domains.truncate(MAX_ENTRIES);
    }
    if let Err(e) = save(&store) {
        tracing::warn!(error = %e, "waf-blocked.json write failed");
    }
}

/// Open URL with the desktop default handler (Firefox / Chrome / …).
pub fn open_in_system_browser(shell: &Shell, url: &str) {
    let uri = if url.contains("://") {
        url.to_string()
    } else {
        format!("https://{url}")
    };
    eprintln!("system browser: launching {uri} via desktop default");
    let launcher = gtk::UriLauncher::new(&uri);
    let weak = shell.downgrade();
    launcher.launch(Some(shell.window()), gio::Cancellable::NONE, move |r| {
        if let Err(e) = r {
            tracing::warn!(error = %e, "system browser launch failed");
            if let Some(s) = weak.upgrade() {
                s.toast(&format!("Could not open system browser: {e}"));
            }
        }
    });
}

/// Open the active tab's URL in the system browser.
pub fn open_active_in_system_browser(shell: &Shell) {
    let Some(id) = shell.active_id() else {
        shell.toast("No active tab");
        return;
    };
    let url = shell
        .browser()
        .tab(&id)
        .map(|t| t.url.clone())
        .unwrap_or_default();
    if url.is_empty() || url.starts_with("about:") || url.starts_with("copper-") {
        shell.toast("Nothing to open in the system browser");
        return;
    }
    if let Some(d) = domain_of(&url) {
        remember_domain(&d);
    }
    open_in_system_browser(shell, &url);
}

/// Navigation started/committed. Auto-offer toast removed (Satellite-as-default loop).
pub fn on_navigated(_shell: &Shell, _id: &TabId) {}

/// Load finished. Challenge detection no longer pops a toast; use Ctrl+Alt+O.
pub fn on_load_finished(_shell: &Shell, _id: &TabId, _page: &WebKitPage) {}

/// Register actions / palette / Tools menu (Ctrl+Alt+O — does not steal Ctrl+Shift+O).
pub fn register(shell: &Shell) {
    register_action(shell, "open-system-browser", &["<Control><Alt>o"], |s| {
        open_active_in_system_browser(s);
    });
    register_command(
        shell,
        Command::new(
            "open-system-browser",
            "Open in System Browser",
            "web-browser-symbolic",
            open_active_in_system_browser,
        )
        .shortcut("Ctrl+Alt+O"),
    );
    register_menu_item(shell, "Open in System Browser", "win.open-system-browser");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_of_strips_path() {
        assert_eq!(
            domain_of("https://www.godaddy.com/help/foo").as_deref(),
            Some("www.godaddy.com")
        );
        assert_eq!(domain_of("about:blank"), None);
    }
}
