//! # Build::Coordinator::Vocabulary::Error_Kind: closed error vocabulary returned by the handle run operations

/// Closed error vocabulary returned by `Handle::Run*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// A stage body returned an error.
	Failed,

	/// The live stage or run was cancelled.
	Cancelled,

	/// The live stage exceeded its deadline.
	Timed_Out,

	/// The live run was superseded by `Invalidate` or `Shutdown`.
	Invalidated,

	/// A different plan is already active.
	Busy,

	/// The permit pool refused admission or the session was closed.
	Rejected,

	/// The session is closed or shut down.
	Closed,

	/// `Run_Mode::Check` refused a writing stage.
	Not_Read_Only,
}
