//! # Runtime::Report::Line: print one record

/// Print one record.
pub fn Fn(Record: Word, Field: &[&str]) {
	super::Capture::Fn(Record, Field);

	println!("{}", Text(Record, Field));
}

use Evidential::Record::{Text::Fn as Text, Word::Enum::RecordWord as Word};
