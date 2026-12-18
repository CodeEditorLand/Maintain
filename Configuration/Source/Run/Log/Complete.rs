//! # Run::Log::Complete: the completion line
//!
//! ## What this is
//!
//! The one line a finished development server prints: green when it exited
//! zero, red when it did not.
//!
//! ## What it refuses
//!
//! - A rewritten text: the two sentences are the contract.

use colored::Colorize;
use ::Evidential::Word;

use crate::Runtime::Report;

/// Print the completion of one run.
pub fn Fn(Success:bool) {
	match Success {
		true => {
			Report::Line(
				Word::Done,
				&[&format!("{}", "Run completed successfully".green())],
			);
		},

		false => {
			Report::Line(
				Word::Fail,
				&[&format!("{}", "Run completed with errors".red())],
			);
		},
	}
}
