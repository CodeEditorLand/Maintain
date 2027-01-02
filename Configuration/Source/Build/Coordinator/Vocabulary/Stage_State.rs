//! # Build::Coordinator::Vocabulary::Stage_State: lifecycle state of one stage inside a run

/// The lifecycle state of one stage inside a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	Pending,

	Running,

	Completed,

	Failed,

	Cancelled,

	Timed_Out,

	Invalidated,

	/// Not started because an earlier stage failed, was cancelled, timed out
	/// or was invalidated.
	Skipped,
}

pub mod Is_Terminal;
