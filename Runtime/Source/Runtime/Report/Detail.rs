//! # Runtime::Report::Detail: print one indented record

/// Print one indented record: a detail of the record above it.
pub fn Fn(Record: Word, Field: &[&str]) {
	super::Capture::Fn(Record, Field);

	println!("{}", Nested(Record, Field));
}

use Evidential::Record::{
	Nested::Fn as Nested,
	Word::Enum::RecordWord as Word,
};
