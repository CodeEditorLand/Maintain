//! # Run::Log::Watch: the watch-mode status line
//!
//! ## What this is
//!
//! The one line that states whether watch mode is on.
//!
//! ## What it refuses
//!
//! - A rewritten text: the two sentences are the contract.

use colored::Colorize;
use ::Evidential::Word;

use crate::Runtime::Report;

/// Print the watch-mode status of one run.
pub fn Fn(Enabled:bool) {
	match Enabled {
		true => {
			Report::Detail(
				Word::Note,
				&[&format!("Watch mode {}", "enabled".green())],
			);
		},

		false => {
			Report::Detail(Word::Note, &["Watch mode disabled"]);
		},
	}
}
