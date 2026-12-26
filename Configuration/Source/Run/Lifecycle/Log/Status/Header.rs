//! # Run::Lifecycle::Log::Status::Header: the run banner
//!
//! ## Contract
//!
//! - `Fn(Profile:&str, Workbench:Option<&str>)`: print a 40-`=` banner with
//!   `Land Run: <Profile>` between the rules, then a `Workbench: <Chosen>`
//!   detail line when `Workbench` is `Some`.
//! - `MUST` keep the 40-character rule width and the label text.
//!
//! ## Limits
//!
//! - Does not print the profile description, environment or switches, and does
//!   not consult configuration.

/// Print the banner of one run.
pub fn Fn(Profile:&str, Workbench:Option<&str>) {

	Report::Line(Word::Section, &["========================================"]);

	Report::Line(Word::Section, &[&format!("Land Run: {}", Profile)]);

	Report::Line(Word::Section, &["========================================"]);

	match Workbench {
		Some(Chosen) => {
			Report::Detail(Word::Note, &[&format!("Workbench: {}", Chosen)]);
		},

		None => {},
	}
}

use Evidential::Record::Word::Enum::Enum as Word;

use crate::Runtime::Report;
