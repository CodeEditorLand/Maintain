
//! # Runtime::Command::Output: the captured result of one command
//!
//! ## What this is
//!
//! The exit code and both streams of one finished external program.
//!
//! ## Why it exists
//!
//! Every program Land drives returns those three things, and keeping them
//! together means a verb decides what a non-zero code means for its own
//! work instead of the seam deciding for it.
//!
//! ## What it refuses
//!
//! - Interpretation: a non-zero code is a fact, not an error. `Command` in
//!   the error enum means the program could not be started, nothing else.
//! - Streaming: output is captured whole. A verb that needs a live stream
//!   uses the streaming seam, not a flag on this type.
//! - A command line: this type holds a result, never the program it ran.

/// The exit code and both streams of one finished command.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// The process exit code, or `-1` when the process was signalled.
	pub Code:i32,

	/// Everything the program wrote to standard output.
	pub Stdout:String,

	/// Everything the program wrote to standard error.
	pub Stderr:String,
}
