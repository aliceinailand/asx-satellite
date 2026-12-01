use crate::date::{days_between, parse_ymd};
use crate::sheet::{Confidence, FactSheet, FactSheetBuilder, SolInput};

/// NMSA 37-1-4 shaped: claim must be filed within `years` of accrual.
pub fn check_statute_of_limitations(input: &SolInput) -> FactSheet {
    let mut missing: Vec<String> = Vec::new();
    let accrual = match parse_ymd(&input.accrual_date) {
        Ok(d) => Some(d),
        Err(_) => {
            missing.push("accrual_date".into());
            None
        }
    };
    let as_of = match parse_ymd(&input.as_of_date) {
        Ok(d) => Some(d),
        Err(_) => {
            missing.push("as_of_date".into());
            None
        }
    };

    let doc = input
        .source_doc
        .clone()
        .unwrap_or_else(|| "sol-record".into());
    let years = if input.years == 0 { 3 } else { input.years };
    let limit_days = (years as i64) * 365; // civil approximation; golden tests use whole years

    let (confidence, verdict, outcome, holding) = match (accrual, as_of) {
        (Some(a), Some(b)) => {
            let elapsed = days_between(a, b);
            if elapsed < 0 {
                (
                    Confidence::Inference,
                    format!(
                        "As-of date {} precedes accrual {}; clock not started.",
                        input.as_of_date, input.accrual_date
                    ),
                    "clock_not_started",
                    "Limitation period has not begun to run.",
                )
            } else if elapsed <= limit_days {
                (
                    Confidence::Verified,
                    format!(
                        "Within {years}-year limitation: {} days elapsed since {} (as of {}).",
                        elapsed, input.accrual_date, input.as_of_date
                    ),
                    "within_limitation",
                    "Claim remains timely under the configured limitation period.",
                )
            } else {
                (
                    Confidence::Verified,
                    format!(
                        "Limitation expired: {} days since {} exceed {years}-year period (as of {}).",
                        elapsed, input.accrual_date, input.as_of_date
                    ),
                    "expired",
                    "Claim is time-barred under the configured limitation period.",
                )
            }
        }
        _ => (
            Confidence::Speculation,
            "Cannot evaluate statute of limitations — dates missing or invalid.".into(),
            "incomplete",
            "HOLD until accrual_date and as_of_date are verified.",
        ),
    };

    let mut b = FactSheetBuilder::new(confidence, verdict)
        .checker("sol")
        .category("Civil Rights | Limitations")
        .amendments(["14th"])
        .events([format!("accrual:{}", input.accrual_date)])
        .outcome(outcome)
        .holding(holding)
        .source(
            doc,
            None,
            format!(
                "accrual={} as_of={} years={}",
                input.accrual_date, input.as_of_date, years
            ),
        )
        .missing(missing);
    if let Some(id) = &input.case_id {
        b = b.case_id(id.clone());
    }
    b.build()
}
