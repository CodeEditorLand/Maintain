//! # Run::Lifecycle::Log::Status::Watch: the watch-mode status line
//!
//! ## Contract
//!
//! - `Fn(Enabled:bool)`: print one `Report::Detail` note stating whether watch
//!   mode is on.
//! - `MUST` print `Watch mode enabled` with `enabled` in green when `Enabled`
//!   is true, and `Watch mode disabled` otherwise.
//! - Refuses any other wording: the `match` on `Enabled` selects one of two
//!   fixed sentences.
//!
//! ## Limits
//!
//! - Does not decide whether watch mode is enabled; the caller passes it.

/// Print the watch-mode status line of one run.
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

use colored::Colorize;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
