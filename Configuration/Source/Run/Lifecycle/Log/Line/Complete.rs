//! # Run::Lifecycle::Log::Line::Complete: the completion line
//!
//! ## Contract
//!
//! - `Fn(Success:bool)`: print the green `Run completed successfully` line when
//!   `Success` is true, otherwise the red `Run completed with errors` line.
//! - `MUST` keep the two sentences and their colours.
//!
//! ## Limits
//!
//! - Does not inspect an exit code or exit the process; the caller supplies
//!   `Success`.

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

use colored::Colorize;

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
