//! # Runtime::Report::Warn: print a non-fatal failure on standard error

use Evidential::Record::{
	Refused::Fn as Refused,
	Word::Enum::Enum as Word,
};

/// Print a non-fatal failure on standard error.
pub fn Fn(Subject:&str, Record:Word, Detail:&str) {
	super::Capture::Fn(Record, &[Subject, Detail]);

	eprintln!("{}", Refused(Subject, Record, Detail));
}
