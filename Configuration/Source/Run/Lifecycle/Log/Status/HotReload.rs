//! # Run::Lifecycle::Log::Status::HotReload: the hot-reload status line
//!
//! ## Contract
//!
//! - `Fn(Enabled:bool, Port:u16)`: print one `Report::Detail` note stating
//!   whether hot reload is on and, when it is, the port in cyan.
//! - `MUST` print `Hot-reload enabled on port <Port>` when `Enabled` is true
//!   and `Hot-reload disabled` otherwise.
//! - Refuses any other wording: the `match` on `Enabled` selects one of two
//!   fixed sentences.
//!
//! ## Limits
//!
//! - Does not decide whether hot reload is enabled or choose the port; the
//!   caller passes both.

/// Print the hot-reload status line of one run.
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

use colored::Colorize;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
