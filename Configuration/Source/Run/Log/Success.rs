//! # Run::Log::Success: the success line
//!
//! ## What this is
//!
//! One green line, used by a caller that wants the colour without a second
//! format.
//!
//! ## What it refuses
//!
//! - A plain line: the colour is the contract.

use colored::Colorize;

use crate::Runtime::Report;
use ::Report::Word;

/// Print one success message.
pub fn Fn(Message:&str) {
	Report::Line(Word::Pass, &[&format!("{}", Message.green())]);
}
