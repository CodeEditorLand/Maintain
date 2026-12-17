//! # Runtime::Report: the record vocabulary and the tab join
//!
//! ## What this is
//!
//! The Maintain-facing name for the shared `Report` vocabulary. `Word`,
//! `Text`, `Nested` and `Refused` live in `Shared/Report` so Factory, the
//! Backplane and the dev telemetry ring use the same tab grammar; this module
//! keeps Maintain's printing helpers (`Line`, `Detail`, `Warn`) and its phase
//! vocabulary.
//!
//! ## Why it exists
//!
//! The output standard fixes the grammar; a grammar with a name table in
//! every module is a grammar that drifts. The vocabulary is one enum below the
//! Elements, so a new record is one variant and every producer spells it the
//! same way.
//!
//! ## What it refuses
//!
//! - A format string: a caller passes fields, and the join is in `Report`.
//! - A second spelling: the record word is the enum's own `Name`.
//! - A tab or a newline in a field: `Clean` folds both to a space before the
//!   join, so one record is always one line.
//! - A prose line outside `note`: a sentence is a `note` record, not a
//!   `println!` of its own.

pub mod Phase;

use std::sync::{Mutex, OnceLock};

pub use ::Report::{Nested, Refused, Text, Word};
use Dev::{Entry, Ring};

fn Telemetry() -> &'static Mutex<Ring> {
	static RING:OnceLock<Mutex<Ring>> = OnceLock::new();

	RING.get_or_init(|| Mutex::new(Ring::New(256)))
}

/// Capture one record into the development telemetry ring.
pub fn Capture(Record:Word, Fields:&[&str]) {
	if let Ok(mut Each) = Telemetry().lock() {
		Each.Push(Record, Fields);
	}
}

/// Take every captured record, oldest first.
pub fn Drained() -> Vec<Entry> {
	match Telemetry().lock() {
		Ok(mut Each) => Each.Drain(),

		Err(_) => Vec::new(),
	}
}

/// Print one record.
pub fn Line(Record:Word, Fields:&[&str]) {
	Capture(Record, Fields);

	println!("{}", Text(Record, Fields));
}

/// Print one indented record: a detail of the record above it.
pub fn Detail(Record:Word, Fields:&[&str]) {
	Capture(Record, Fields);

	println!("{}", Nested(Record, Fields));
}

/// Print a non-fatal failure on standard error.
pub fn Warn(Subject:&str, Record:Word, Detail:&str) {
	Capture(Record, &[Subject, Detail]);

	eprintln!("{}", Refused(Subject, Record, Detail));
}
