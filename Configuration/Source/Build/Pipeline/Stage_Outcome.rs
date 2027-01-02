//! # Build::Pipeline::Stage_Outcome: Shared outcome of one DAG stage.
//!
//! ## Contract
//!
//! - `Struct`: shared outcome of one DAG stage.
//!
//! ## Limits
//!
//! - Declaration and method children only; each child owns its contract.

/// Shared outcome of one DAG stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Semantic stage.
	pub Stage: Stage,

	/// Stable stage id (`Stage::ID()`).
	pub ID: String,

	/// Ran, resumed or failed.
	pub Status: Status,

	/// Checkpoint cache decision when the stage was probed.
	pub Cache: Option<Hosted::Stage::Cache_Status>,

	/// Checkpoint rebuild reason when the stage was probed.
	pub Why: Option<Hosted::Stage::Why_Rebuilt>,

	/// Whether the stage body changed anything.
	pub Changed: bool,

	/// Stage detail or checkpoint note.
	pub Detail: String,
}

use crate::Build::Pipeline::{
	Stage::Enum as Stage,
	Status::Enum as Status,
};
