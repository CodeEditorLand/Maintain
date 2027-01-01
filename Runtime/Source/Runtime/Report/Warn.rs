//! # Runtime::Report::Warn: print a non-fatal failure on standard error

/// Print a non-fatal failure on standard error.
pub fn Fn(Subject: &str, Record: Word, Detail: &str) {
	super::Capture::Fn(Record, &[Subject, Detail]);

	Hosted::BestEffort_Stderr!("{}", Refused(Subject, Record, Detail));
}

use Evidential::Record::{
	Refused::Fn as Refused,
	Word::Enum::RecordWord as Word,
};
