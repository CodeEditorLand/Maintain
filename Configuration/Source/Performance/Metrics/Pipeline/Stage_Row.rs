//! # Performance::Metrics::Pipeline::Stage_Row: one Build::Pipeline stage outcome row
//!
//! ## Contract
//!
//! - `Struct`: one `Build::Pipeline` stage outcome row: semantic stage
//!   id/label, status, checkpoint cache/why decision, change flag and detail.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared
//!   contract.

/// One `Build::Pipeline` stage outcome row for the shared metrics report:
/// semantic stage id/label, status, checkpoint cache/why decision, change flag
/// and detail (the resume/skip reason).
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Semantic stage id (`Build::Pipeline::Stage::Enum::ID()`).
	pub Stage: String,

	/// Human stage label.
	pub Label: String,

	/// `ran`, `resumed` or `failed`.
	pub Status: String,

	/// Checkpoint cache decision when the stage was probed.
	pub Cache: Option<String>,

	/// Checkpoint rebuild reason when the stage was probed.
	pub Why: Option<String>,

	/// Whether the stage body changed anything.
	pub Changed: bool,

	/// Stage detail or checkpoint note (the resume/skip reason).
	pub Detail: String,
}
