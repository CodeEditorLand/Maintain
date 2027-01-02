//! # Build::Coordinator::Vocabulary::Reject_Reason: why an admission was refused

/// Why an admission was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// Another plan is active in this session.
	Busy,

	/// The session is closed or shut down.
	Closed,

	/// The permit pool refused the stage operation.
	Capacity,

	/// `Run_Mode::Check` was asked to run a stage that is not read-only.
	Not_Read_Only,
}
