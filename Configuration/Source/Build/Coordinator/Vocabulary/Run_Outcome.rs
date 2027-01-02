//! # Build::Coordinator::Vocabulary::Run_Outcome: the outcome of one run as a whole

/// The outcome of one run as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	Running,

	Completed,

	Failed,

	Cancelled,

	Timed_Out,

	Invalidated,
}
