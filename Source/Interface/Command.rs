//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Command.rs
//=============================================================================//
// Module: Command
//
// Brief Description: The captured result of one external command.
//
// WHY THIS EXISTS:
// ================
//
// Every external program Land drives returns three things: an exit code and
// two streams. Keeping them together means a verb decides what a non-zero
// code means for its own work, instead of the seam deciding for it or the
// verb reading a stream it never captured.
//
// WHAT IT REFUSES:
// ================
//
// - Interpretation: a non-zero code is a fact, not an error. `Command` in
//   the error type means the program could not be started, nothing else.
// - Streaming: output is captured whole. A verb that needs a live stream
//   needs a different type, not a flag on this one.
// - A command line: this type holds a result, never the program it ran.
//=============================================================================//

/// The exit code and both streams of one finished command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Output {
	/// The process exit code, or `-1` when the process was signalled.
	pub Code:i32,

	/// Everything the program wrote to standard output.
	pub Stdout:String,

	/// Everything the program wrote to standard error.
	pub Stderr:String,
}
