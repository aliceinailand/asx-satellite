//! Deterministic FactSheet engine for Alison Scorpion / ASX Satellite.
//!
//! The LLM never produces numbers or legal citations. This crate computes a
//! structured [`FactSheet`]; any probabilistic layer may only pick, rank, or
//! explain around it — then re-validate against `sources`.
//!
//! Zero I/O. No network. No LLM dependency.

mod checks;
mod date;
mod sheet;

pub use checks::{
    check_contradiction, check_lien, check_notarial, check_statute_of_limitations, run_all,
    CheckRequest,
};
pub use date::{DateYmd, days_between, parse_ymd};
pub use sheet::{
    Confidence, ContradictionInput, FactSheet, FactSheetBuilder, LienInput, NotarialInput,
    SolInput, SourceRef,
};
