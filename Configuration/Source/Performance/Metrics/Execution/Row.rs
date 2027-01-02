//! # Performance::Metrics::Execution::Row: execution lane metrics
//!
//! ## Contract
//!
//! - `Struct`: execution lane metrics from
//!   `Hosted::Execution::Metrics::Snapshot`; `From<&Snapshot>` projects one
//!   snapshot.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Execution lane metrics from `Hosted::Execution::Metrics::Snapshot`.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	pub Interactive: Lane_Row,

	pub Normal: Lane_Row,

	pub Background: Lane_Row,

	pub Tracked: usize,

	pub Direct: u64,
}

impl From<&Hosted::Execution::Metrics::Snapshot> for Struct {
	fn from(Value: &Hosted::Execution::Metrics::Snapshot) -> Self {
		Struct {
			Interactive: Lane_Row::from(&Value.Interactive),

			Normal: Lane_Row::from(&Value.Normal),

			Background: Lane_Row::from(&Value.Background),

			Tracked: Value.Tracked,

			Direct: Value.Direct,
		}
	}
}

use crate::Performance::Metrics::Execution::Lane::Struct as Lane_Row;
