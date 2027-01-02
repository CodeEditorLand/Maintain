//! # Build::Watch::Stage_Work: one watch-loop data type
//!
//! ## Contract
//!
//! - `Struct`: the former `Watch::Stage_Work` struct verbatim.
//!
//! ## Limits
//!
//! - Data/method leaf only.

/// One affected semantic stage with its checkpoint identity and reasons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The affected stage in `Build::Pipeline` DAG order.
	pub Stage: crate::Build::Pipeline::Stage::Enum,

	/// The semantic checkpoint key of the stage (`Stage::Checkpoint_Key`).
	pub Key: String,

	/// Deterministic reasons the stage is affected.
	pub Reasons: Vec<String>,
}


use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use bbtree::unsync::BBTreeSet;
