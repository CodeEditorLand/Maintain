//! # Build::Coordinator::View::Snapshot: immutable point-in-time view published through Latest

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	pub Generation: u64,

	/// The live run, when one is active.
	pub Active: Option<Run_View>,

	/// The most recently settled run, kept for post-run inspection.
	pub Last: Option<Run_View>,

	pub Closed: bool,

	pub Counters: Counters,

	/// Retained ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative ledger evictions.
	pub Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

use crate::Build::Coordinator::{
    Outcome::Record::Struct as Record,
    View::{Counters::Struct as Counters, Run_View::Struct as Run_View},
};
