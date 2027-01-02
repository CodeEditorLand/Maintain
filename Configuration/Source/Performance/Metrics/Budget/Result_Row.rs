//! # Performance::Metrics::Budget::Result_Row: one evaluated budget row
//!
//! ## Contract
//!
//! - `Struct`: one evaluated budget row (`ID`, `Unit`, `Baseline`, `Measured`,
//!   `Evaluation`), with a relative evaluation through
//!   `Hosted::Stage::Budget::Policy::Evaluate` when both values are present.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics::Budget`; the parent module owns the
//!   shared contract.

/// One evaluated budget row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Budget identifier.
	pub ID: String,

	/// Value unit.
	pub Unit: String,

	/// Baseline value, when both reports carried the source telemetry.
	pub Baseline: Option<u64>,

	/// Measured value, when both reports carried the source telemetry.
	pub Measured: Option<u64>,

	/// Relative evaluation through `Hosted::Stage::Budget::Policy::Evaluate`.
	pub Evaluation: Option<Hosted::Stage::Budget::Evaluation>,
}
