//! # Performance::Metrics::Stage::Outcome_Row: one per-run pipeline stage outcome
//!
//! ## Contract
//!
//! - `Struct`: one per-run pipeline stage outcome (`Cache`, `Ran`, `Resumed`,
//!   `Failed`) for the shared stage-savings projection.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One per-run pipeline stage outcome for the shared stage-savings projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Cache decision of the stage probe, when one was made.
	pub Cache: Option<Hosted::Stage::Cache_Status>,

	/// Whether the stage body ran and succeeded.
	pub Ran: bool,

	/// Whether a current checkpoint resumed the stage.
	pub Resumed: bool,

	/// Whether the stage body failed.
	pub Failed: bool,
}
