use crate::date::parse_ymd;
use crate::sheet::{Confidence, FactSheet, FactSheetBuilder, LienInput};

/// NMSA 47-16-6(B)-shaped: lien requires unpaid assessment; payment before
/// recording means the statutory foundation is absent.
pub fn check_lien(input: &LienInput) -> FactSheet {
    let mut missing: Vec<String> = Vec::new();
    let pay = match parse_ymd(&input.payment_posted_date) {
        Ok(d) => Some(d),
        Err(_) => {
            missing.push("payment_posted_date".into());
            None
        }
    };
    let rec = match parse_ymd(&input.lien_recorded_date) {
        Ok(d) => Some(d),
        Err(_) => {
            missing.push("lien_recorded_date".into());
            None
        }
    };

    let doc = input
        .source_doc
        .clone()
        .unwrap_or_else(|| "lien-record".into());

    let (confidence, verdict, outcome, holding) = match (pay, rec) {
        (Some(p), Some(r)) if p < r => (
            Confidence::Verified,
            format!(
                "Lien recorded {} after payment posted {} — unpaid-assessment foundation absent.",
                input.lien_recorded_date, input.payment_posted_date
            ),
            "lien_unsustainable",
            "Under NMSA 47-16-6(B)-shaped rule, a lien cannot arise without an unpaid assessment; payment before recording defeats that foundation.",
        ),
        (Some(p), Some(r)) if p == r => (
            Confidence::Inference,
            format!(
                "Payment and recording share date {} — need account-ledger detail to confirm unpaid balance at recording.",
                input.payment_posted_date
            ),
            "same_day_ambiguous",
            "Same-day payment and recording requires ledger proof of unpaid balance at the moment of recording.",
        ),
        (Some(_), Some(_)) => (
            Confidence::Verified,
            format!(
                "Payment posted {} is after lien recorded {} — payment does not retroactively erase recording-time arrears without more facts.",
                input.payment_posted_date, input.lien_recorded_date
            ),
            "payment_after_recording",
            "Payment after recording does not by itself prove the assessment was unpaid at recording; further account facts required for a full defense.",
        ),
        _ => (
            Confidence::Speculation,
            "Cannot evaluate lien — payment or recording date missing/invalid.".into(),
            "incomplete",
            "HOLD until payment_posted_date and lien_recorded_date are verified.",
        ),
    };

    let mut b = FactSheetBuilder::new(confidence, verdict)
        .checker("lien")
        .category("HOA | Lien")
        .events([
            format!("payment_posted:{}", input.payment_posted_date),
            format!("lien_recorded:{}", input.lien_recorded_date),
        ])
        .outcome(outcome)
        .holding(holding)
        .source(
            doc,
            None,
            format!(
                "payment_posted={} lien_recorded={}",
                input.payment_posted_date, input.lien_recorded_date
            ),
        )
        .missing(missing);
    if let Some(id) = &input.case_id {
        b = b.case_id(id.clone());
    }
    b.build()
}
