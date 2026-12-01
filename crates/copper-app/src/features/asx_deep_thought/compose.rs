//! Pure Deep Thought Brief transform: research tabs → structured answer-form (42).
//! No GTK, no LLM — unit-testable on its own.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Literary form id: Deep Thought’s answer shape (“42”), not a corpus count.
pub const FORM_ID: &str = "42";

/// One open research tab (or note-backed URL) fed into the transform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResearchInput {
    pub title: String,
    pub url: String,
    pub note: Option<String>,
    pub private: bool,
    pub incognito: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Evidence {
    /// Stable ordered id: E1, E2, …
    pub id: String,
    pub title: String,
    pub url: String,
    pub domain: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Connection {
    pub a: String,
    pub b: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BriefStats {
    pub tabs_considered: usize,
    pub tabs_skipped_private: usize,
    pub evidence_count: usize,
    pub domain_count: usize,
    pub notes_count: usize,
    pub connection_count: usize,
}

/// Structured local “answer” artifact (Deep Thought ~ 42 answer-form).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeepThoughtBrief {
    pub form: String,
    pub question: String,
    pub slug: String,
    pub created: String,
    pub evidence: Vec<Evidence>,
    pub open_variables: Vec<String>,
    pub connections: Vec<Connection>,
    /// Deterministic provisional answer body (markdown); not model-generated.
    pub answer_body: String,
    pub stats: BriefStats,
}

/// Host from a URL, lowercased; empty if unparseable / blank.
pub fn domain_of(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed == "about:blank" {
        return String::new();
    }
    if let Ok(u) = url::Url::parse(trimmed) {
        return u.host_str().unwrap_or("").to_ascii_lowercase();
    }
    // Fallback for bare hosts.
    trimmed
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

fn title_tokens(title: &str) -> BTreeSet<String> {
    title
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| t.len() >= 3)
        .map(|t| t.to_string())
        .collect()
}

fn slugify(name: &str) -> String {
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
    if s.is_empty() {
        "brief".into()
    } else {
        s.chars().take(60).collect()
    }
}

/// Compose a Deep Thought Brief from research inputs.
///
/// Skips private/incognito and empty/about:blank URLs. Orders evidence by
/// domain then title. Builds open variables, pairwise connections, and a
/// deterministic answer shell referencing evidence ids.
pub fn compose_brief(question: &str, inputs: &[ResearchInput], created: &str) -> DeepThoughtBrief {
    let q = {
        let t = question.trim();
        if t.is_empty() {
            "What does this research set answer?".to_string()
        } else {
            t.to_string()
        }
    };

    let mut skipped = 0usize;
    let mut usable: Vec<&ResearchInput> = Vec::new();
    for t in inputs {
        if t.private || t.incognito {
            skipped += 1;
            continue;
        }
        if t.url.trim().is_empty() || t.url.trim() == "about:blank" {
            continue;
        }
        usable.push(t);
    }

    usable.sort_by(|a, b| {
        let da = domain_of(&a.url);
        let db = domain_of(&b.url);
        da.cmp(&db)
            .then_with(|| a.title.to_ascii_lowercase().cmp(&b.title.to_ascii_lowercase()))
            .then_with(|| a.url.cmp(&b.url))
    });

    let mut evidence = Vec::with_capacity(usable.len());
    let mut domains: BTreeMap<String, usize> = BTreeMap::new();
    let mut notes_count = 0usize;
    for (i, t) in usable.iter().enumerate() {
        let domain = domain_of(&t.url);
        *domains.entry(domain.clone()).or_insert(0) += 1;
        let note = t
            .note
            .as_ref()
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());
        if note.is_some() {
            notes_count += 1;
        }
        let title = if t.title.trim().is_empty() {
            domain.clone()
        } else {
            t.title.trim().to_string()
        };
        evidence.push(Evidence {
            id: format!("E{}", i + 1),
            title,
            url: t.url.trim().to_string(),
            domain,
            note,
        });
    }

    let mut open_variables = Vec::new();
    let without_notes: Vec<&str> = evidence
        .iter()
        .filter(|e| e.note.is_none())
        .map(|e| e.id.as_str())
        .collect();
    if !without_notes.is_empty() && !evidence.is_empty() {
        open_variables.push(format!(
            "Evidence lacking notes: {}",
            without_notes.join(", ")
        ));
    }
    if evidence.is_empty() {
        open_variables.push("No non-private research tabs to cite.".into());
    }
    if domains.len() == 1 && evidence.len() > 1 {
        open_variables.push(format!(
            "Single-domain concentration: all {} sources on {}",
            evidence.len(),
            domains.keys().next().unwrap()
        ));
    }
    if domains.len() > 1 {
        let max = domains.values().copied().max().unwrap_or(0);
        if max * 2 >= evidence.len() && evidence.len() >= 3 {
            if let Some((dom, _)) = domains.iter().find(|(_, c)| **c == max) {
                open_variables.push(format!(
                    "Dominant domain {dom} holds {max}/{} evidence items",
                    evidence.len()
                ));
            }
        }
    }

    // Pairwise connections: same domain, or ≥2 shared title tokens.
    let mut connections = Vec::new();
    for i in 0..evidence.len() {
        for j in (i + 1)..evidence.len() {
            let a = &evidence[i];
            let b = &evidence[j];
            if !a.domain.is_empty() && a.domain == b.domain {
                connections.push(Connection {
                    a: a.id.clone(),
                    b: b.id.clone(),
                    reason: format!("same domain {}", a.domain),
                });
                continue;
            }
            let ta = title_tokens(&a.title);
            let tb = title_tokens(&b.title);
            let shared: Vec<_> = ta.intersection(&tb).cloned().collect();
            if shared.len() >= 2 {
                connections.push(Connection {
                    a: a.id.clone(),
                    b: b.id.clone(),
                    reason: format!("shared tokens: {}", shared.join(", ")),
                });
            }
        }
    }

    let answer_body = render_answer_body(&q, &evidence, &open_variables, &connections, &domains);
    let stats = BriefStats {
        tabs_considered: inputs.len(),
        tabs_skipped_private: skipped,
        evidence_count: evidence.len(),
        domain_count: domains.len(),
        notes_count,
        connection_count: connections.len(),
    };

    DeepThoughtBrief {
        form: FORM_ID.into(),
        question: q.clone(),
        slug: slugify(&q),
        created: created.into(),
        evidence,
        open_variables,
        connections,
        answer_body,
        stats,
    }
}

fn render_answer_body(
    question: &str,
    evidence: &[Evidence],
    open_variables: &[String],
    connections: &[Connection],
    domains: &BTreeMap<String, usize>,
) -> String {
    let mut out = String::new();
    out.push_str("# Deep Thought Brief (form 42)\n\n");
    out.push_str("## Question\n");
    out.push_str(question);
    out.push_str("\n\n## Ordered Evidence\n");
    if evidence.is_empty() {
        out.push_str("_None — open research tabs (non-Incognito) and retry._\n");
    } else {
        for e in evidence {
            out.push_str(&format!("- **[{}]** {} — {}\n", e.id, e.title, e.url));
            if let Some(n) = &e.note {
                out.push_str(&format!("  - note: {}\n", n.replace('\n', " ")));
            }
        }
    }
    out.push_str("\n## Connections\n");
    if connections.is_empty() {
        out.push_str("_No shared-domain or multi-token title links detected._\n");
    } else {
        for c in connections {
            out.push_str(&format!("- {} ↔ {}: {}\n", c.a, c.b, c.reason));
        }
    }
    out.push_str("\n## Open Variables\n");
    if open_variables.is_empty() {
        out.push_str("_None flagged._\n");
    } else {
        for v in open_variables {
            out.push_str(&format!("- {v}\n"));
        }
    }
    out.push_str("\n## Provisional Answer Shell\n");
    out.push_str(&format!(
        "Form **{FORM_ID}** over {} evidence item(s) across {} domain(s).\n",
        evidence.len(),
        domains.len()
    ));
    if let Some((dom, count)) = domains.iter().max_by_key(|(_, c)| *c) {
        out.push_str(&format!(
            "Primary cluster: `{dom}` ({count}). Cite "
        ));
        let ids: Vec<_> = evidence
            .iter()
            .filter(|e| e.domain == *dom)
            .map(|e| e.id.as_str())
            .collect();
        out.push_str(&ids.join(", "));
        out.push_str(" when answering from that cluster.\n");
    }
    if !evidence.is_empty() {
        out.push_str("Cross-check remaining ids before treating any single source as decisive.\n");
    }
    out.push_str("\n## Deterministic Score\n");
    out.push_str(&format!(
        "evidence={}; domains={}; notes={}; connections={}; form={FORM_ID}\n",
        evidence.len(),
        domains.len(),
        evidence.iter().filter(|e| e.note.is_some()).count(),
        connections.len()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(title: &str, url: &str, note: Option<&str>) -> ResearchInput {
        ResearchInput {
            title: title.into(),
            url: url.into(),
            note: note.map(|s| s.into()),
            private: false,
            incognito: false,
        }
    }

    #[test]
    fn compose_skips_private_and_builds_ordered_evidence() {
        let inputs = vec![
            tab("Zeta Paper", "https://arxiv.org/abs/1", Some("main claim")),
            ResearchInput {
                title: "Secret".into(),
                url: "https://evil.example/x".into(),
                note: None,
                private: true,
                incognito: false,
            },
            tab("Alpha Docs", "https://docs.example.com/a", None),
            tab("Alpha Guide", "https://docs.example.com/b", Some("howto")),
            ResearchInput {
                title: "Incog".into(),
                url: "https://hidden.test/".into(),
                note: None,
                private: false,
                incognito: true,
            },
        ];
        let brief = compose_brief("How does Alpha work?", &inputs, "1700000000");
        assert_eq!(brief.form, FORM_ID);
        assert_eq!(brief.question, "How does Alpha work?");
        assert!(!brief.slug.is_empty());
        assert_eq!(brief.stats.tabs_skipped_private, 2);
        assert_eq!(brief.stats.evidence_count, 3);
        assert_eq!(brief.evidence.len(), 3);
        // Ordered by domain then title: arxiv, docs..., docs...
        assert_eq!(brief.evidence[0].id, "E1");
        assert_eq!(brief.evidence[0].domain, "arxiv.org");
        assert_eq!(brief.evidence[1].domain, "docs.example.com");
        assert_eq!(brief.evidence[2].domain, "docs.example.com");
        // Same-domain connection between the two docs tabs.
        assert!(
            brief
                .connections
                .iter()
                .any(|c| c.reason.contains("same domain")),
            "expected same-domain connection, got {:?}",
            brief.connections
        );
        assert!(brief.answer_body.contains("form 42") || brief.answer_body.contains("Form **42**"));
        assert!(brief.answer_body.contains("[E1]"));
        assert!(brief.answer_body.contains("How does Alpha work?"));
        assert!(brief.stats.notes_count >= 2);
        assert!(!brief.open_variables.is_empty() || brief.stats.notes_count == brief.evidence.len());
    }

    #[test]
    fn empty_inputs_still_yield_structured_shell() {
        let brief = compose_brief("", &[], "1");
        assert_eq!(brief.form, "42");
        assert_eq!(brief.stats.evidence_count, 0);
        assert!(!brief.answer_body.is_empty());
        assert!(brief
            .open_variables
            .iter()
            .any(|v| v.contains("No non-private")));
    }

    #[test]
    fn deep_thought_accel_is_not_pin_tab() {
        // Pin-tab owns Ctrl+Shift+D; Brief must advertise a different chord.
        assert_eq!(
            crate::features::asx_deep_thought::DEEP_THOUGHT_ACCEL_GTK,
            "<Control><Shift>b"
        );
        assert_eq!(
            crate::features::asx_deep_thought::DEEP_THOUGHT_ACCEL_LABEL,
            "Ctrl+Shift+B"
        );
        assert_ne!(
            crate::features::asx_deep_thought::DEEP_THOUGHT_ACCEL_GTK,
            "<Control><Shift>d"
        );
    }
}
