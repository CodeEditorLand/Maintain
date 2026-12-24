//! # Runtime::Report::Line: print one record

use Evidential::Record::{
	Text::Fn as Text,
	Word::Enum::Enum as Word,
};

/// Print one record.
pub fn Fn(Record:Word, Field:&[&str]) {
	super::Capture::Fn(Record, Field);

	println!("{}", Text(Record, Field));
}
