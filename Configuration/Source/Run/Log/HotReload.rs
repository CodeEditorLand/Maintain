//! # Run::Log::HotReload: the hot-reload status line
//!
//! ## What this is
//!
//! The one line that states whether hot reload is on, and the port it is on
//! when it is.
//!
//! ## What it refuses
//!
//! - A rewritten text: the two sentences are the contract.

use colored::Colorize;
use ::Evidential::Word;

use crate::Runtime::Report;

/// Print the hot-reload status of one run.
pub fn Fn(Enabled:bool, Port:u16) {
	match Enabled {
		true => {
			Report::Detail(
				Word::Note,
				&[&format!(
					"Hot-reload enabled on port {}",
					Port.to_string().cyan()
				)],
			);
		},

		false => {
			Report::Detail(Word::Note, &["Hot-reload disabled"]);
		},
	}
}
