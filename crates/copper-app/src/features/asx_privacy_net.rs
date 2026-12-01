//! Privacy gates for app-initiated network lookups (RDAP, sitemap HEAD).
//!
//! User navigation is never blocked. These settings only control background
//! requests the app makes on the user's behalf.

use crate::features::asx_safety;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const FILE: &str = "privacy-net.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacyNet {
    /// Master off: no RDAP, no sitemap HEAD, no automated external metadata.
    #[serde(default)]
    pub block_external_website_data: bool,
    #[serde(default = "default_true")]
    pub allow_rdap: bool,
    #[serde(default = "default_true")]
    pub allow_sitemap_check: bool,
    #[serde(default = "default_true")]
    pub respect_robots_txt: bool,
    #[serde(default = "default_true")]
    pub strip_referrer_on_automated: bool,
    /// Glob patterns (simple `*`) matched against the *target* of automated requests.
    #[serde(default)]
    pub blocked_patterns: Vec<String>,
    /// Whitelist override (checked before blocked).
    #[serde(default)]
    pub allowed_patterns: Vec<String>,
}

fn default_true() -> bool {
    true
}

impl Default for PrivacyNet {
    fn default() -> Self {
        Self {
            block_external_website_data: false,
            allow_rdap: true,
            allow_sitemap_check: true,
            respect_robots_txt: true,
            strip_referrer_on_automated: true,
            blocked_patterns: Vec::new(),
            allowed_patterns: Vec::new(),
        }
    }
}

fn path() -> PathBuf {
    asx_safety::config_dir().join(FILE)
}

pub fn load() -> PrivacyNet {
    std::fs::read(path())
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn save(cfg: &PrivacyNet) {
    let dir = asx_safety::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(bytes) = serde_json::to_vec_pretty(cfg) {
        let tmp = dir.join("privacy-net.json.tmp");
        if std::fs::write(&tmp, &bytes).is_ok() {
            let _ = std::fs::rename(tmp, path());
        }
    }
}

fn glob_match(pat: &str, target: &str) -> bool {
    let pat = pat.trim().to_ascii_lowercase();
    let target = target.to_ascii_lowercase();
    if pat.is_empty() {
        return false;
    }
    if pat == "*" {
        return true;
    }
    // Simple glob: only `*` wildcards.
    let parts: Vec<&str> = pat.split('*').collect();
    if parts.len() == 1 {
        return target == pat || target.ends_with(&format!(".{pat}")) || target.contains(&pat);
    }
    let mut rest = target.as_str();
    if !parts[0].is_empty() {
        if !rest.starts_with(parts[0]) {
            return false;
        }
        rest = &rest[parts[0].len()..];
    }
    for (i, p) in parts.iter().enumerate().skip(1) {
        if p.is_empty() {
            if i == parts.len() - 1 {
                return true;
            }
            continue;
        }
        match rest.find(p) {
            Some(idx) => rest = &rest[idx + p.len()..],
            None => return false,
        }
    }
    true
}

/// Whether an automated request to `target_host_or_url` is allowed.
pub fn automated_allowed(target_host_or_url: &str) -> bool {
    let cfg = load();
    if cfg.block_external_website_data {
        return false;
    }
    let host = target_host_or_url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or(target_host_or_url)
        .to_ascii_lowercase();

    for p in &cfg.allowed_patterns {
        if glob_match(p, &host) || glob_match(p, target_host_or_url) {
            return true;
        }
    }
    for p in &cfg.blocked_patterns {
        if glob_match(p, &host) || glob_match(p, target_host_or_url) {
            return false;
        }
    }
    true
}

pub fn rdap_allowed(domain: &str) -> bool {
    let cfg = load();
    if cfg.block_external_website_data || !cfg.allow_rdap {
        return false;
    }
    automated_allowed(domain)
}

pub fn sitemap_allowed(domain: &str) -> bool {
    let cfg = load();
    if cfg.block_external_website_data || !cfg.allow_sitemap_check {
        return false;
    }
    automated_allowed(domain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob_star_gov() {
        assert!(glob_match("*.gov", "court.gov"));
        assert!(glob_match("*.gov", "www.court.gov"));
        assert!(!glob_match("*.gov", "example.com"));
    }

    #[test]
    fn allow_list_logic() {
        let mut cfg = PrivacyNet::default();
        cfg.blocked_patterns = vec!["*.gov".into()];
        cfg.allowed_patterns = vec!["rdap.gov".into()];
        let host = "rdap.gov";
        let allowed = cfg
            .allowed_patterns
            .iter()
            .any(|p| glob_match(p, host));
        let blocked = cfg
            .blocked_patterns
            .iter()
            .any(|p| glob_match(p, host));
        assert!(allowed);
        assert!(blocked);
        // allow wins when checked first
        assert!(allowed || !blocked);
    }
}
