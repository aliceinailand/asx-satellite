//! WAF / bot-manager challenge detection → system-browser escape hatch.
//!
//! WebKitGTK cannot pass Akamai Bot Manager / Cloudflare Turnstile TLS+JS
//! fingerprinting. When a challenge page is detected (or a known-blocked
//! domain is revisited), offer "Open in system browser" via the desktop
//! default handler. Cache domains in `waf-blocked.json` (max 100).

use crate::actions::{Command, register_action, register_command, register_menu_item};
use crate::features::asx_safety;
use crate::shell::{GtkShell, Shell};
use copper_core::TabId;
use copper_engine::{PageView, World};
use copper_engine_webkitgtk::WebKitPage;
use gtk4 as gtk;
use gtk4::gio;
use gtk4::prelude::*;
use libadwaita as adw;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::path::PathBuf;
use std::time::{Duration, Instant};

const FILE_NAME: &str = "waf-blocked.json";
const MAX_ENTRIES: usize = 100;
/// Don't re-toast the same domain within this window.
const TOAST_COOLDOWN: Duration = Duration::from_secs(45);

const DETECT_JS: &str = r#"(function(){
  try {
    const t = (document.title || '').toLowerCase();
    const b = document.body ? (document.body.innerText || '').toLowerCase() : '';
    return !!(
      t.includes('just a moment') ||
      t.includes('access denied') ||
      t.includes('attention required') ||
      b.includes("something isn't right") ||
      b.includes('browser is a bit unusual') ||
      b.includes('enable javascript and cookies') ||
      !!document.querySelector('[data-akamai-bm], #challenge-form, #cf-challenge-widget, #cf-please-wait')
    );
  } catch (e) { return false; }
})()"#;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Store {
    #[serde(default)]
    domains: Vec<String>,
}

thread_local! {
    static LAST_TOAST: RefCell<Option<(String, Instant)>> = const { RefCell::new(None) };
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

fn known_blocked(domain: &str) -> bool {
    let store = load();
    store.domains.iter().any(|d| d.eq_ignore_ascii_case(domain))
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

fn system_browser_name() -> String {
    gio::AppInfo::default_for_uri_scheme("https")
        .or_else(|| gio::AppInfo::default_for_uri_scheme("http"))
        .map(|a| a.name().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "system browser".into())
}

/// Open URL with the desktop default handler (Firefox / Chrome / …).
pub fn open_in_system_browser(shell: &Shell, url: &str) {
    let uri = if url.contains("://") {
        url.to_string()
    } else {
        format!("https://{url}")
    };
    eprintln!(
        "WAF block / system browser: launching {uri} via desktop default"
    );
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
        // User chose the escape hatch — remember so next visit prompts early.
        remember_domain(&d);
    }
    open_in_system_browser(shell, &url);
}

fn should_toast(domain: &str) -> bool {
    LAST_TOAST.with(|c| {
        let mut slot = c.borrow_mut();
        if let Some((prev, at)) = slot.as_ref() {
            if prev == domain && at.elapsed() < TOAST_COOLDOWN {
                return false;
            }
        }
        *slot = Some((domain.to_string(), Instant::now()));
        true
    })
}

fn offer_system_browser(shell: &Shell, url: &str, domain: &str, known: bool) {
    if !should_toast(domain) {
        return;
    }
    eprintln!("WAF block detected: {domain} — offering system browser fallback");
    if !known {
        remember_domain(domain);
    }
    let browser = system_browser_name();
    let msg = if known {
        format!("This site often blocks the built-in browser. Open in {browser}?")
    } else {
        format!("This site blocked the built-in browser. Open in {browser}?")
    };
    let t = adw::Toast::new(&msg);
    t.set_button_label(Some(&format!("Open in {browser}")));
    t.set_timeout(0); // stays until dismissed or acted on
    let weak = shell.downgrade();
    let url = url.to_string();
    t.connect_button_clicked(move |_| {
        if let Some(s) = weak.upgrade() {
            open_in_system_browser(&s, &url);
        }
    });
    shell.ui().toasts.add_toast(t);
}

/// Navigation started/committed: prompt early for known WAF-blocked domains.
pub fn on_navigated(shell: &Shell, id: &TabId) {
    let url = shell
        .browser()
        .tab(id)
        .map(|t| t.url.clone())
        .unwrap_or_default();
    let Some(domain) = domain_of(&url) else {
        return;
    };
    if known_blocked(&domain) {
        offer_system_browser(shell, &url, &domain, true);
    }
}

/// Load finished: run in-page challenge detectors.
pub fn on_load_finished(shell: &Shell, id: &TabId, page: &WebKitPage) {
    let url = shell
        .browser()
        .tab(id)
        .map(|t| t.url.clone())
        .unwrap_or_default();
    let Some(domain) = domain_of(&url) else {
        return;
    };
    // Already prompted for a known domain on navigate — still re-check so a
    // first-time challenge gets remembered.
    let weak = shell.downgrade();
    let page = page.clone();
    let url_c = url.clone();
    let domain_c = domain.clone();
    glib::spawn_future_local(async move {
        // Brief settle so challenge DOM/title can appear.
        glib::timeout_future(Duration::from_millis(400)).await;
        let blocked = match page.eval(DETECT_JS, &World::Page).await {
            Ok(v) => v.as_bool().unwrap_or(false),
            Err(e) => {
                tracing::debug!(error = %e, "waf detect eval failed");
                false
            }
        };
        if !blocked {
            return;
        }
        let Some(shell) = weak.upgrade() else { return };
        offer_system_browser(&shell, &url_c, &domain_c, known_blocked(&domain_c));
    });
}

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

    #[test]
    fn detect_js_is_nonempty() {
        assert!(DETECT_JS.contains("just a moment"));
        assert!(DETECT_JS.contains("browser is a bit unusual"));
    }
}
