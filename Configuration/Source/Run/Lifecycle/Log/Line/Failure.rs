//! # Run::Lifecycle::Log::Line::Failure: the error line
//!
//! ## Contract
//!
//! - `Fn(Message:&str)`: print `Message` in red through `Report::Warn` with
//!   scope `run` and `Word::Fail` on standard error.
//! - `MUST` colour the message red.
//!
//! ## Limits
//!
//! - Does not add detail beyond the report word and scope, and does not exit.

/// Print one error message.
pub fn Fn(Message:&str) {

	Report::Warn("run", Word::Fail, &format!("{}", Message.red()));
}

use colored::Colorize;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
