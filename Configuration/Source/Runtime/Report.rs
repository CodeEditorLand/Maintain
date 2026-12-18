//! # Runtime::Report: the record vocabulary and the tab join
//!
//! ## What this is
//!
//! The Maintain-facing name for the shared `Report` vocabulary. `Word`,
//! `Text`, `Nested` and `Refused` live in `Shared/Report` so Factory, the
//! Connective and the dev telemetry ring use the same tab grammar; this module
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

pub mod Phase {
	//! # Report::Phase: the word a dry run and a write share
	//!
	//! ## What this is
	//!
	//! The one choice between the plan's wording and the write's wording:
	//! `would configure` in a dry run, `configured` in a write.
	//!
	//! ## Why it exists
	//!
	//! Every verb that honours `--DryRun` printed the same two-arm match, and
	//! thirty copies of it were thirty chances for one verb to say `would` in a
	//! write or the past tense in a plan. One function means the distinction is
	//! made once.
	//!
	//! ## What it refuses
	//!
	//! - A third state: a verb either planned or wrote; there is no other arm.
	//! - A formatted word: both spellings are static, so a caller cannot build
	//!   a sentence the report grammar does not know.
	//!
	//! Implementation detail: `Fn` is the only function here.

	/// The plan's word, or the write's word.
	pub fn Fn(
		DryRun:bool,

		Would:&'static str,

		Did:&'static str,
	) -> &'static str {
		match DryRun {
			true => Would,

			false => Did,
		}
	}
}

use ::Evidential::{Nested, Refused, Text, Word};
use Pulse::Entry;

/// Capture one record into the development telemetry ring.
pub fn Capture(Record:Word, Fields:&[&str]) { Pulse::Capture(Record, Fields); }

/// Take every captured record, oldest first.
pub fn Drained() -> Vec<Entry> { Pulse::Drained() }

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
