//! # Build::Coordinator::View::Run_View: one run as seen through Snapshot and Subscribe

/// One run as seen through `Handle::Snapshot()` / `Handle::Subscribe()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Run: u64,

	pub Generation: u64,

	pub Plan_Key: String,

	pub Outcome: Run_Outcome,

	/// The current stage index while running; `None` after settlement.
	pub Current: Option<usize>,

	pub Stages: Vec<Stage_View>,

	/// Number of callers coalesced onto this run, including the first.
	pub Waiters: usize,

	pub Duration_Ms: u64,

	pub Message: Option<String>,
}

use crate::Build::Coordinator::{
    View::Stage_View::Struct as Stage_View,
    Vocabulary::Run_Outcome::Enum as Run_Outcome,
};
