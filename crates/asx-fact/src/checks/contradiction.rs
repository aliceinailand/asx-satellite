use crate::date::parse_ymd;
use crate::sheet::{Confidence, FactSheet, FactSheetBuilder, ContradictionInput};

fn norm_name(s: &str) -> String {
    s.split_whitespace()
        .map(|w| w.to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Cross-document date/name mismatch detector.
pub fn check_contradiction(input: &ContradictionInput) -> FactSheet {
    let mut missing: Vec<String> = Vec::new();
    let mut conflicts: Vec<String> = Vec::new();

    match (&input.date_a, &input.date_b) {
        (None, None) => missing.push("date_pair".into()),
        (Some(a), Some(b)) => {
            let pa = parse_ymd(a);
            let pb = parse_ymd(b);
            match (pa, pb) {
                (Ok(da), Ok(db)) if da != db => {
                    conflicts.push(format!(
                        "date mismatch: {}={} vs {}={}",
                        input.doc_a, a, input.doc_b, b
                    ));
                }
                (Ok(_), Ok(_)) => {}
                _ => missing.push("date_parse".into()),
            }
        }
        _ => missing.push("date_pair".into()),
    }

    match (&input.name_a, &input.name_b) {
        (None, None) => {
            // names optional if dates provided
        }
        (Some(a), Some(b)) => {
            if norm_name(a) != norm_name(b) {
                conflicts.push(format!(
                    "name mismatch: {}={:?} vs {}={:?}",
                    input.doc_a, a, input.doc_b, b
                ));
            }
        }
        _ => missing.push("name_pair".into()),
    }

    let (confidence, verdict, outcome, holding) = if !conflicts.is_empty() {
        (
            Confidence::Verified,
            format!("Contradiction detected: {}", conflicts.join("; ")),
            "contradiction_found",
            "Structured fields disagree across documents; treat as a record conflict, not a narrative gap.",
        )
    } else if !missing.is_empty() {
        (
            Confidence::Speculation,
            format!(
                "Insufficient paired fields to test contradiction. Missing: {}.",
                missing.join(", ")
            ),
            "incomplete",
            "HOLD — need matching date and/or name pairs on both documents.",
        )
    } else {
        (
            Confidence::Verified,
            format!(
                "No date/name contradiction between {} and {}.",
                input.doc_a, input.doc_b
            ),
            "consistent",
            "Paired structured fields agree across the two documents.",
        )
    };

    let mut b = FactSheetBuilder::new(confidence, verdict)
        .checker("contradiction")
        .category("Record | Consistency")
        .events(conflicts.clone())
        .outcome(outcome)
        .holding(holding)
        .source(
            format!("{}|{}", input.doc_a, input.doc_b),
            None,
            format!("conflicts={}", conflicts.len()),
        )
        .missing(missing);
    if let Some(id) = &input.case_id {
        b = b.case_id(id.clone());
    }
    b.build()
}
