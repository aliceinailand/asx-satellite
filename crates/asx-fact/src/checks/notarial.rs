use crate::sheet::{Confidence, FactSheet, FactSheetBuilder, NotarialInput};

/// Completeness of a notarial certificate from structured flags.
pub fn check_notarial(input: &NotarialInput) -> FactSheet {
    let mut missing: Vec<String> = Vec::new();
    if !input.has_stamp {
        missing.push("notarial_stamp".into());
    }
    if !input.has_date {
        missing.push("notarial_date".into());
    }
    if !input.has_signature {
        missing.push("notarial_signature".into());
    }

    let doc = input
        .source_doc
        .clone()
        .unwrap_or_else(|| "notarial-certificate".into());

    let complete = missing.is_empty();
    let (confidence, verdict, outcome, holding) = if complete {
        (
            Confidence::Verified,
            "Notarial certificate presents stamp, date, and signature.".into(),
            "certificate_complete",
            "Structured flags show a complete notarial certificate face.",
        )
    } else {
        (
            Confidence::Verified,
            format!(
                "Notarial certificate incomplete — missing: {}.",
                missing.join(", ")
            ),
            "certificate_incomplete",
            "Incomplete notarial certificate face under structured completeness check (stamp/date/signature).",
        )
    };

    let mut b = FactSheetBuilder::new(confidence, verdict)
        .checker("notarial")
        .category("Notarial | Certificate")
        .events(["notarial_completeness_check"])
        .outcome(outcome)
        .holding(holding)
        .source(
            doc,
            None,
            format!(
                "stamp={} date={} signature={}",
                input.has_stamp, input.has_date, input.has_signature
            ),
        )
        .missing(missing);
    if let Some(id) = &input.case_id {
        b = b.case_id(id.clone());
    }
    b.build()
}
