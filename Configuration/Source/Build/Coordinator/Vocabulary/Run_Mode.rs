//! # Build::Coordinator::Vocabulary::Run_Mode: whether a run may write or must stay read-only

/// Whether a run may write (a real build) or must stay read-only (a check).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// A real build run; stage bodies may write.
	Build,

	/// A read-only check run: writing stages are refused before admission and
	/// stage bodies run under the thread-local `Facts::Read_Only` guard.
	Check,
}
