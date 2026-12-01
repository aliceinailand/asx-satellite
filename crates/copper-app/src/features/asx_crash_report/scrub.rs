//! Scrub crash report strings before they touch disk.

use super::store::Report;

const BACKTRACE_CAP: usize = 8 * 1024;
const FILE_CAP: usize = 64 * 1024;

/// Scrub a free-form string: `$HOME` → `~`, known token shapes → `[REDACTED]`.
pub fn scrub_text(input: &str) -> String {
    let mut s = input.to_string();
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            s = s.replace(&home, "~");
        }
    }
    s = redact_token_shapes(&s);
    s
}

pub fn scrub_report_strings(report: &mut Report) {
    report.panic_message = scrub_text(&report.panic_message);
    report.location = scrub_text(&report.location);
    report.thread = scrub_text(&report.thread);
    report.backtrace = scrub_text(&report.backtrace);
    if report.backtrace.len() > BACKTRACE_CAP {
        report.backtrace.truncate(BACKTRACE_CAP);
        report.backtrace.push_str("\n…[truncated]");
    }
}

/// Shrink longest fields until JSON ≤ 64 KB.
pub fn enforce_size_cap(report: &mut Report) {
    for _ in 0..32 {
        let Ok(bytes) = serde_json::to_vec(report) else {
            return;
        };
        if bytes.len() <= FILE_CAP {
            return;
        }
        // Truncate the longest string field.
        let lens = [
            ("backtrace", report.backtrace.len()),
            ("panic_message", report.panic_message.len()),
            ("location", report.location.len()),
        ];
        let Some((name, len)) = lens.iter().max_by_key(|(_, l)| *l) else {
            return;
        };
        if *len < 64 {
            return;
        }
        let new_len = (*len * 3) / 4;
        match *name {
            "backtrace" => {
                report.backtrace.truncate(new_len);
                report.backtrace.push_str("…[cap]");
            }
            "panic_message" => {
                report.panic_message.truncate(new_len);
                report.panic_message.push_str("…[cap]");
            }
            "location" => {
                report.location.truncate(new_len);
                report.location.push_str("…[cap]");
            }
            _ => return,
        }
    }
}

fn redact_token_shapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some((end, _)) = match_secret(bytes, i) {
            out.push_str("[REDACTED]");
            i = end;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// Returns (end_index_exclusive, kind) if a secret starts at `i`.
fn match_secret(bytes: &[u8], i: usize) -> Option<(usize, &'static str)> {
    // ghp_[A-Za-z0-9]{36}
    if starts_with(bytes, i, b"ghp_") {
        let end = consume_alnum(bytes, i + 4, 36, 36)?;
        return Some((end, "ghp"));
    }
    // sk-[A-Za-z0-9]{20,}
    if starts_with(bytes, i, b"sk-") {
        let end = consume_alnum(bytes, i + 3, 20, 256)?;
        return Some((end, "sk"));
    }
    // Bearer\s+[A-Za-z0-9._-]{20,}
    if starts_with_ci(bytes, i, b"Bearer") {
        let mut j = i + 6;
        while j < bytes.len() && bytes[j].is_ascii_whitespace() {
            j += 1;
        }
        let end = consume_tokenish(bytes, j, 20, 512)?;
        return Some((end, "bearer"));
    }
    // AKIA[A-Z0-9]{16}
    if starts_with(bytes, i, b"AKIA") {
        let end = consume_upper_alnum(bytes, i + 4, 16, 16)?;
        return Some((end, "akia"));
    }
    // xox[baprs]-[A-Za-z0-9-]{10,}
    if starts_with(bytes, i, b"xox")
        && i + 4 < bytes.len()
        && matches!(bytes[i + 3], b'b' | b'a' | b'p' | b'r' | b's')
        && bytes.get(i + 4) == Some(&b'-')
    {
        let end = consume_alnum_dash(bytes, i + 5, 10, 256)?;
        return Some((end, "xox"));
    }
    None
}

fn starts_with(bytes: &[u8], i: usize, prefix: &[u8]) -> bool {
    bytes.get(i..i + prefix.len()) == Some(prefix)
}

fn starts_with_ci(bytes: &[u8], i: usize, prefix: &[u8]) -> bool {
    let Some(slice) = bytes.get(i..i + prefix.len()) else {
        return false;
    };
    slice
        .iter()
        .zip(prefix.iter())
        .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

fn consume_alnum(bytes: &[u8], start: usize, min: usize, max: usize) -> Option<usize> {
    let mut j = start;
    while j < bytes.len() && j - start < max && bytes[j].is_ascii_alphanumeric() {
        j += 1;
    }
    if j - start >= min {
        Some(j)
    } else {
        None
    }
}

fn consume_upper_alnum(bytes: &[u8], start: usize, min: usize, max: usize) -> Option<usize> {
    let mut j = start;
    while j < bytes.len()
        && j - start < max
        && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit())
    {
        j += 1;
    }
    if j - start >= min {
        Some(j)
    } else {
        None
    }
}

fn consume_tokenish(bytes: &[u8], start: usize, min: usize, max: usize) -> Option<usize> {
    let mut j = start;
    while j < bytes.len()
        && j - start < max
        && (bytes[j].is_ascii_alphanumeric() || matches!(bytes[j], b'.' | b'_' | b'-'))
    {
        j += 1;
    }
    if j - start >= min {
        Some(j)
    } else {
        None
    }
}

fn consume_alnum_dash(bytes: &[u8], start: usize, min: usize, max: usize) -> Option<usize> {
    let mut j = start;
    while j < bytes.len()
        && j - start < max
        && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-')
    {
        j += 1;
    }
    if j - start >= min {
        Some(j)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redact_ghp_and_akia() {
        let s = "tok ghp_ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijkl end AKIAIOSFODNN7EXAMPLE x";
        let out = scrub_text(s);
        assert!(out.contains("[REDACTED]"));
        assert!(!out.contains("ghp_ABCD"));
        assert!(!out.contains("AKIAIOSFODNN7EXAMPLE"));
    }
}
