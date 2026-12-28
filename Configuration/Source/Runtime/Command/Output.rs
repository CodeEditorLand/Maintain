//! # Runtime::Command::Output: the captured result of one command
//!
//! ## Contract
//!
//! - `Struct`: the captured result of one finished command: `Code`, `Stdout`
//!   and `Stderr`; `Code` is the exit code or `-1` when the process was
//!   signalled.
//! - `MUST NOT` interpret a non-zero code as an error (mechanism: the type has
//!   no error variant and derives `Default`).
//! - `MUST NOT` hold the command line (mechanism: the type has only three
//!   fields).
//!
//! ## Limits
//!
//! - Does not distinguish a signalled process from exit code `-1`.
//! - Does not indicate truncation; callers capture the whole streams.
//! - Does not carry the program name or arguments.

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
