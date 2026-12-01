//! Speculative warm-up v1: visit-frequency tracker + DIY DNS prefetch.
//! PrefetchCache / prerender / WebKit fork expose stay design-only.

use crate::features::asx_safety;
use crate::shell::Shell;
use copper_core::settings::keys;
use copper_core::TabId;
use copper_engine_webkitgtk::WebKitPage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use url::Url;

const FILE: &str = "visit_stats.json";
const DNS_CAP: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct VisitStats {
    /// Registrable-ish host → visit count (LOADED navigations).
    #[serde(default)]
    hosts: HashMap<String, u64>,
}

fn path() -> PathBuf {
    asx_safety::config_dir().join(FILE)
}

fn load() -> VisitStats {
    let p = path();
    std::fs::read(&p)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(stats: &VisitStats) {
    let dir = asx_safety::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(bytes) = serde_json::to_vec_pretty(stats) {
        let tmp = dir.join("visit_stats.json.tmp");
        if std::fs::write(&tmp, &bytes).is_ok() {
            let _ = std::fs::rename(&tmp, path());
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

pub fn register(_shell: &Shell) {}

/// Record a successful load into visit_stats (skips private / Incognito).
pub fn record_visit(shell: &Shell, id: &TabId) {
    if !asx_safety::feature_on(shell, keys::FEATURE_SPECULATIVE_WARMUP) {
        return;
    }
    let Some(tab) = shell.browser().tab(id).cloned() else {
        return;
    };
    if tab.private || tab.incognito {
        return;
    }
    let Some(host) = host_of(&tab.url) else {
        return;
    };
    let mut stats = load();
    *stats.hosts.entry(host).or_insert(0) += 1;
    save(&stats);
}

/// DIY DNS warm for hosts in `urls` plus top visit_stats hosts.
pub fn warm_dns_for_urls(shell: &Shell, urls: &[String]) {
    if !asx_safety::feature_on(shell, keys::FEATURE_SPECULATIVE_WARMUP) {
        return;
    }
    let mut hosts: Vec<String> = urls.iter().filter_map(|u| host_of(u)).collect();
    let stats = load();
    let mut ranked: Vec<(String, u64)> = stats
        .hosts
        .iter()
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (h, _) in ranked {
        if !hosts.iter().any(|x| x == &h) {
            hosts.push(h);
        }
    }
    hosts.truncate(DNS_CAP);
    if hosts.is_empty() {
        return;
    }
    // Fire-and-forget: OS resolver cache warms for later WebKit connects.
    std::thread::spawn(move || {
        for host in hosts {
            let _ = std::net::ToSocketAddrs::to_socket_addrs(&(host.as_str(), 443));
        }
    });
}

/// Optional page hook (visit counting is also wired from `features::page_created`).
pub fn on_page_created(_shell: &Shell, _id: &TabId, _page: &WebKitPage) {}