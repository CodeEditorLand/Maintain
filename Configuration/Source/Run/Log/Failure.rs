//! # Run::Log::Failure: the error line
//!
//! ## What this is
//!
//! One red line, used by a caller that wants the colour without a second
//! format.
//!
//! ## What it refuses
//!
//! - A plain line: the colour is the contract.
//! - A swallowed message: the text is the record's detail, on stderr.

use colored::Colorize;
use ::Evidential::Word;

use crate::Runtime::Report;

/// Print one error message.
pub fn Fn(Message:&str) {
	Report::Warn("run", Word::Fail, &format!("{}", Message.red()));
}
