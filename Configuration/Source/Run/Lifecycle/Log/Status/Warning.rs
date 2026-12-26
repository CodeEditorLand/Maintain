//! # Run::Lifecycle::Log::Status::Warning: the warning line
//!
//! ## Contract
//!
//! - `Fn(Message:&str)`: report one non-fatal `Warn` on standard error under
//!   the subject `"run"`, with `Message` colored yellow.
//! - `MUST` route through `Report::Warn` with subject `"run"` and `Word::Warn`.
//! - Refuses a plain message: `Message.yellow()` is applied unconditionally.
//!
//! ## Limits
//!
//! - Does not stop the run or change the exit code; it prints a warning only.
//! - Does not choose the subject or record word; both are fixed here.

/// Print one warning message in yellow.
pub fn Fn(Message:&str) {

	Report::Warn("run", Word::Warn, &format!("{}", Message.yellow()));
}

use colored::Colorize;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
