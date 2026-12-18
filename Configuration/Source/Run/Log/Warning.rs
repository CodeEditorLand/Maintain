//! # Run::Log::Warning: the warning line
//!
//! ## What this is
//!
//! One yellow line, used by a caller that wants the colour without a second
//! format.
//!
//! ## What it refuses
//!
//! - A plain line: the colour is the contract.

use colored::Colorize;
use ::Evidential::Word;

use crate::Runtime::Report;

/// Print one warning message.
pub fn Fn(Message:&str) {
	Report::Warn("run", Word::Warn, &format!("{}", Message.yellow()));
}
