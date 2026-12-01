//! Five golden fixtures from the Gates / CABQ record themes.
//! Structured inputs only — this crate does not scrape PDFs.

use asx_fact::{
    check_contradiction, check_lien, check_notarial, check_statute_of_limitations, Confidence,
    ContradictionInput, LienInput, NotarialInput, SolInput,
};

/// 1. Lien: payment posted before recording → unsustainable (NMSA 47-16-6(B) shape).
#[test]
fn golden_lien_payment_before_recording() {
    let sheet = check_lien(&LienInput {
        payment_posted_date: "2025-03-10".into(),
        lien_recorded_date: "2025-03-21".into(),
        case_id: Some("hoa-lien-2025".into()),
        source_doc: Some("account-ledger + recorded-lien".into()),
    });
    assert_eq!(sheet.checker.as_deref(), Some("lien"));
    assert_eq!(sheet.confidence, Confidence::Verified);
    assert_eq!(sheet.outcome.as_deref(), Some("lien_unsustainable"));
    assert!(sheet.missing.is_empty());
    assert!(sheet.aletheia_hold().is_none());
    assert!(!sheet.sources.is_empty());
}

/// 2. Notarial certificate incomplete (stamp missing) — Jan 15 / certificate theme.
#[test]
fn golden_notarial_incomplete_no_stamp() {
    let sheet = check_notarial(&NotarialInput {
        has_stamp: false,
        has_date: true,
        has_signature: true,
        case_id: Some("notarial-certificate".into()),
        source_doc: Some("notarial-certificate-face".into()),
    });
    assert_eq!(sheet.outcome.as_deref(), Some("certificate_incomplete"));
    assert!(sheet.missing.iter().any(|m| m == "notarial_stamp"));
    assert_eq!(
        sheet.aletheia_hold().as_deref(),
        Some("HOLD — record incomplete. Missing: notarial_stamp")
    );
}

/// 3. Statute of limitations — injury July 5–6 2025, evaluate Nov 29 2026 → still timely (3y).
#[test]
fn golden_sol_section_1983_timely() {
    let sheet = check_statute_of_limitations(&SolInput {
        accrual_date: "2025-07-05".into(),
        as_of_date: "2026-11-29".into(),
        years: 3,
        case_id: Some("gates-1983".into()),
        source_doc: Some("incident-timeline".into()),
    });
    assert_eq!(sheet.outcome.as_deref(), Some("within_limitation"));
    assert_eq!(sheet.confidence, Confidence::Verified);
    assert!(sheet.amendments.iter().any(|a| a == "14th"));
}

/// 4. 311 / fire vs code-enforcement date contradiction.
#[test]
fn golden_311_fire_vs_enforcement_date_gap() {
    let sheet = check_contradiction(&ContradictionInput {
        doc_a: "fire-incident-report".into(),
        doc_b: "code-enforcement-claim".into(),
        date_a: Some("2025-07-05".into()),
        date_b: Some("2025-08-25".into()),
        name_a: None,
        name_b: None,
        case_id: Some("311-gap".into()),
    });
    assert_eq!(sheet.outcome.as_deref(), Some("contradiction_found"));
    assert_eq!(sheet.confidence, Confidence::Verified);
    assert!(sheet.verdict.contains("date mismatch"));
}

/// 5. Monell-shaped predicate: named officials across docs disagree on actor identity
///    (structured name mismatch) — flags conflict for counsel; does not invent liability.
#[test]
fn golden_monell_actor_name_mismatch() {
    let sheet = check_contradiction(&ContradictionInput {
        doc_a: "hearing-transcript".into(),
        doc_b: "cease-desist-roster".into(),
        date_a: Some("2026-01-15".into()),
        date_b: Some("2026-01-15".into()),
        name_a: Some("Jose Lujan".into()),
        name_b: Some("Joseph Lujan".into()),
        case_id: Some("monell-predicate".into()),
    });
    assert_eq!(sheet.outcome.as_deref(), Some("contradiction_found"));
    assert!(sheet.verdict.contains("name mismatch"));
    assert_eq!(sheet.case_id.as_deref(), Some("monell-predicate"));
}
