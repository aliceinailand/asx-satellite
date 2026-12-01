//! Rule checkers — pure functions over structured inputs.

mod contradiction;
mod lien;
mod notarial;
mod sol;

pub use contradiction::check_contradiction;
pub use lien::check_lien;
pub use notarial::check_notarial;
pub use sol::check_statute_of_limitations;

use crate::sheet::{
    ContradictionInput, FactSheet, LienInput, NotarialInput, SolInput,
};

/// Run every applicable checker from a bundled request payload.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct CheckRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sol: Option<SolInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lien: Option<LienInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notarial: Option<NotarialInput>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contradiction: Option<ContradictionInput>,
}

pub fn run_all(req: &CheckRequest) -> Vec<FactSheet> {
    let mut out = Vec::new();
    if let Some(s) = &req.sol {
        out.push(check_statute_of_limitations(s));
    }
    if let Some(l) = &req.lien {
        out.push(check_lien(l));
    }
    if let Some(n) = &req.notarial {
        out.push(check_notarial(n));
    }
    if let Some(c) = &req.contradiction {
        out.push(check_contradiction(c));
    }
    out
}
