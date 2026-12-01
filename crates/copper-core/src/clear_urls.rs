//! Strip common tracking query parameters (ClearURLs-class).
//! Pure: no I/O. Safe to call on every navigate / open.

use url::Url;

/// Exact query keys removed (case-insensitive).
const EXACT: &[&str] = &[
    "fbclid",
    "gclid",
    "gclsrc",
    "dclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "twclid",
    "li_fat_id",
    "yclid",
    "mc_eid",
    "mc_cid",
    "_ga",
    "_gl",
    "igshid",
    "vero_conv",
    "vero_id",
    "wickedid",
    "ref_src",
    "ref_url",
    "mkt_tok",
    "spm",
    "scm",
    "ncid",
    "nr_email_referer",
    "hscta",
    "hsctatracking",
    "__hsfp",
    "__hssc",
    "__hstc",
];

/// Prefixes removed (case-insensitive), e.g. `utm_source`.
const PREFIXES: &[&str] = &["utm_", "mtm_", "pk_", "ito_", "hsa_"];

/// Return `url` with tracking query keys stripped. Unchanged if nothing matched
/// or the string is not an `http(s)` URL.
pub fn strip_tracking(url: &str) -> String {
    let Ok(mut parsed) = Url::parse(url) else {
        return url.to_string();
    };
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return url.to_string();
    }
    let pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    if pairs.is_empty() {
        return url.to_string();
    }
    let before = pairs.len();
    let kept: Vec<(String, String)> = pairs
        .into_iter()
        .filter(|(k, _)| !is_tracking_key(k))
        .collect();
    if kept.len() == before {
        return url.to_string();
    }
    if kept.is_empty() {
        parsed.set_query(None);
    } else {
        let q = url::form_urlencoded::Serializer::new(String::new())
            .extend_pairs(&kept)
            .finish();
        parsed.set_query(Some(&q));
    }
    parsed.to_string()
}

fn is_tracking_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    if EXACT.iter().any(|e| *e == lower) {
        return true;
    }
    PREFIXES.iter().any(|p| lower.starts_with(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_utm_and_fbclid() {
        let raw = "https://example.com/a?utm_source=x&id=1&fbclid=abc&utm_medium=y";
        let clean = strip_tracking(raw);
        assert_eq!(clean, "https://example.com/a?id=1");
    }

    #[test]
    fn leaves_clean_urls_alone() {
        let raw = "https://example.com/a?id=1&q=hello";
        assert_eq!(strip_tracking(raw), raw);
    }

    #[test]
    fn drops_query_entirely_when_only_trackers() {
        let raw = "https://example.com/path?utm_campaign=c&gclid=1";
        assert_eq!(strip_tracking(raw), "https://example.com/path");
    }

    #[test]
    fn ignores_non_http() {
        let raw = "about:blank?utm_source=x";
        assert_eq!(strip_tracking(raw), raw);
    }
}
