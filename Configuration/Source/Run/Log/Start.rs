//! # Run::Log::Start: the start line
//!
//! ## What this is
//!
//! The one line printed immediately before the development command starts,
//! carrying the command as it will be typed.
//!
//! ## What it refuses
//!
//! - A rewritten text: the label is the contract.

use ::Evidential::Word;

use crate::Runtime::Report;

/// Print the start of one run command.
pub fn Fn(Command:&str) {
	Report::Line(Word::Note, &[&format!("Starting run: {}", Command)]);
}
