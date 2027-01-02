//! # Build::Coordinator::View::Counters: lifecycle counters of one session read into an immutable Snapshot

/// Lifecycle counters of one session, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	pub Runs_Submitted: u64,

	pub Runs_Completed: u64,

	pub Runs_Failed: u64,

	pub Runs_Cancelled: u64,

	pub Runs_Timed_Out: u64,

	pub Runs_Invalidated: u64,

	pub Stages_Started: u64,

	pub Stages_Completed: u64,

	pub Stages_Failed: u64,

	pub Stages_Cancelled: u64,

	pub Stages_Timed_Out: u64,

	pub Stages_Invalidated: u64,

	pub Stages_Skipped: u64,

	/// Duplicate runs that joined an existing in-flight run with the same plan
	/// key in the same generation.
	pub Coalesced: u64,

	/// Admissions refused because the session was busy, closed, at capacity or
	/// asked to run a writing stage in `Run_Mode::Check`.
	pub Rejected: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,
}
