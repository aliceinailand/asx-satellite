//! Deterministic Alison voice — wraps FactSheet delivery. No LLM. Mirrors
//! `asx-browser/bridge/voice.py` so local Reason and bridge stay in sync.

use asx_fact::{Confidence, FactSheet};

/// Format a FactSheet (or Aletheia hold) into Alison's delivery voice.
pub fn deliver(sheet: &FactSheet, aletheia_hold: Option<&str>) -> String {
    if let Some(hold) = aletheia_hold {
        if !sheet.missing.is_empty() {
            return format!(
                "I can't confirm this. The record is incomplete. Missing: {}. I won't guess.",
                sheet.missing.join(", ")
            );
        }
        return format!("{hold} I won't guess.");
    }

    let verdict = sheet.verdict.trim();
    let (doc, page, quote) = sheet
        .sources
        .first()
        .map(|s| {
            (
                s.doc.as_str(),
                s.page,
                s.quote.as_str(),
            )
        })
        .unwrap_or(("", None, ""));
    let page_bit = page.map(|p| format!(", p.{p}")).unwrap_or_default();

    match sheet.confidence {
        Confidence::Verified => {
            if doc.is_empty() {
                format!("Confirmed. {verdict}")
            } else {
                format!("Confirmed. {verdict} Source: {doc}{page_bit}.")
            }
        }
        Confidence::Inference => {
            let lead = if quote.is_empty() {
                String::new()
            } else {
                format!("Based on {quote}, ")
            };
            format!(
                "{lead}{verdict} Confidence: medium. No contradicting record found in the FactSheet."
            )
        }
        Confidence::Speculation => format!(
            "This is an inference, not a verified fact. {verdict} I'd want more evidence before relying on this."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asx_fact::FactSheetBuilder;

    #[test]
    fn verified_includes_source() {
        let sheet = FactSheetBuilder::new(Confidence::Verified, "Lien unsustainable.")
            .source("NMSA 47-16-6(B)", Some(3), "payment before recording")
            .build();
        let s = deliver(&sheet, None);
        assert!(s.starts_with("Confirmed."));
        assert!(s.contains("NMSA 47-16-6(B)"));
        assert!(s.contains("p.3"));
    }

    #[test]
    fn hold_refuses_to_guess() {
        let sheet = FactSheetBuilder::new(Confidence::Speculation, "incomplete")
            .missing(["payment_posted_date"])
            .build();
        let hold = sheet.aletheia_hold();
        let s = deliver(&sheet, hold.as_deref());
        assert!(s.contains("I won't guess"));
        assert!(s.contains("payment_posted_date"));
    }
}
