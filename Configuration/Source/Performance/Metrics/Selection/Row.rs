//! # Performance::Metrics::Selection::Row: Gate/Validate selection savings and outcome-cache reuse
//!
//! ## Contract
//!
//! - `Struct`: Gate/Validate selection savings and outcome-cache reuse
//!   (`Selection`, `Outcome_Runs`, `Outcome_Hits`, `Outcome_Executed`).
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// Gate/Validate selection savings and outcome-cache reuse.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Plan selection counts.
	pub Selection: Selection,

	/// Runs of `Maintain.Gate*`/`Maintain.Validate*` stages observed in the
	/// trace.
	pub Outcome_Runs: u64,

	/// Those runs served by a recorded passing outcome (`Cache_Status::Hit`).
	pub Outcome_Hits: u64,

	/// Those runs that executed their body (`Outcome_Runs - Outcome_Hits`).
	pub Outcome_Executed: u64,
}

use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
