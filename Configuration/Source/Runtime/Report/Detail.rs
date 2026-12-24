//! # Runtime::Report::Detail: print one indented record

use Evidential::Record::{
	Nested::Fn as Nested,
	Word::Enum::Enum as Word,
};

/// Print one indented record: a detail of the record above it.
pub fn Fn(Record:Word, Field:&[&str]) {
	super::Capture::Fn(Record, Field);

	println!("{}", Nested(Record, Field));
}
