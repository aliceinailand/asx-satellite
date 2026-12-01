//! FactSheet schema — the only structured payload a probabilistic layer may see.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    Verified,
    Inference,
    Speculation,
}

impl Confidence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Inference => "inference",
            Self::Speculation => "speculation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRef {
    pub doc: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    pub quote: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactSheet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub amendments: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holding: Option<String>,
    pub confidence: Confidence,
    #[serde(default)]
    pub sources: Vec<SourceRef>,
    /// Human-readable deterministic verdict (no LLM).
    pub verdict: String,
    /// Fields/records still required under Aletheia mode.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// Checker id that produced this sheet (e.g. `lien`, `sol`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checker: Option<String>,
}

impl FactSheet {
    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }

    pub fn aletheia_hold(&self) -> Option<String> {
        if self.missing.is_empty() {
            None
        } else {
            Some(format!(
                "HOLD — record incomplete. Missing: {}",
                self.missing.join(", ")
            ))
        }
    }
}

#[derive(Debug)]
pub struct FactSheetBuilder {
    inner: FactSheet,
}

impl FactSheetBuilder {
    pub fn new(confidence: Confidence, verdict: impl Into<String>) -> Self {
        Self {
            inner: FactSheet {
                case_id: None,
                category: None,
                amendments: Vec::new(),
                events: Vec::new(),
                actor: None,
                outcome: None,
                holding: None,
                confidence,
                sources: Vec::new(),
                verdict: verdict.into(),
                missing: Vec::new(),
                checker: None,
            },
        }
    }

    pub fn case_id(mut self, id: impl Into<String>) -> Self {
        self.inner.case_id = Some(id.into());
        self
    }
    pub fn category(mut self, c: impl Into<String>) -> Self {
        self.inner.category = Some(c.into());
        self
    }
    pub fn amendments(mut self, a: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.inner.amendments = a.into_iter().map(Into::into).collect();
        self
    }
    pub fn events(mut self, e: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.inner.events = e.into_iter().map(Into::into).collect();
        self
    }
    pub fn actor(mut self, a: impl Into<String>) -> Self {
        self.inner.actor = Some(a.into());
        self
    }
    pub fn outcome(mut self, o: impl Into<String>) -> Self {
        self.inner.outcome = Some(o.into());
        self
    }
    pub fn holding(mut self, h: impl Into<String>) -> Self {
        self.inner.holding = Some(h.into());
        self
    }
    pub fn source(
        mut self,
        doc: impl Into<String>,
        page: Option<u32>,
        quote: impl Into<String>,
    ) -> Self {
        self.inner.sources.push(SourceRef {
            doc: doc.into(),
            page,
            quote: quote.into(),
        });
        self
    }
    pub fn missing(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.inner.missing = items.into_iter().map(Into::into).collect();
        self
    }
    pub fn checker(mut self, id: impl Into<String>) -> Self {
        self.inner.checker = Some(id.into());
        self
    }
    pub fn build(self) -> FactSheet {
        self.inner
    }
}

/// Structured input for NMSA 37-1-4 / §1983-style limitation math.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SolInput {
    /// Claim accrual / injury date (YYYY-MM-DD).
    pub accrual_date: String,
    /// Filing / evaluation date (YYYY-MM-DD).
    pub as_of_date: String,
    /// Limitation period in years (NM personal injury / §1983 practice: 3).
    #[serde(default = "default_sol_years")]
    pub years: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_doc: Option<String>,
}

fn default_sol_years() -> u32 {
    3
}

/// Lien validity: payment posted before recording → lien cannot be sustained
/// under NMSA 47-16-6(B)-shaped rule (unpaid assessment required).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LienInput {
    pub payment_posted_date: String,
    pub lien_recorded_date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_doc: Option<String>,
}

/// Notarial certificate completeness flags (structured; not PDF OCR).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotarialInput {
    pub has_stamp: bool,
    pub has_date: bool,
    pub has_signature: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_doc: Option<String>,
}

/// Two document dates/names that should agree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContradictionInput {
    pub doc_a: String,
    pub doc_b: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_a: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_b: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_a: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_b: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case_id: Option<String>,
}
