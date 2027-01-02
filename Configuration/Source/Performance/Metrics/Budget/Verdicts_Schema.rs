//! # Performance::Metrics::Budget::Verdicts_Schema: schema tag of the additive budget-verdict export
//!
//! ## Contract
//!
//! - `Const: &str`: schema tag `Land.PerformanceBudgetVerdicts/1` of the additive
//!   budget-verdict JSON/JSONL export.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// Schema tag of the additive budget-verdict JSON/JSONL export.
pub const Const: &str = "Land.PerformanceBudgetVerdicts/1";
