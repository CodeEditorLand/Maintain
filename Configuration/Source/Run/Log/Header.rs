//! # Run::Log::Header: the run banner
//!
//! ## What this is
//!
//! The three-line banner that opens a run, plus the workbench line when a
//! workbench is known.
//!
//! ## What it refuses
//!
//! - A rewritten text: the rule width and the label are the contract.
//! - A logger: the banner is a record, so it prints whether or not a log
//!   backend was configured.

use ::Evidential::Word;

use crate::Runtime::Report;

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
