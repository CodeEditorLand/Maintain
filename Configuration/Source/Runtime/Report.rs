//! # Runtime::Report: the record vocabulary and the tab join
//!
//! ## Contract
//!
//! - `Phase::Fn(<DryRun>, <Would>, <Did>) -> &'static str`: returns `<Would>`
//!   when `<DryRun>` is true, `<Did>` otherwise.
//! - `Capture(<Record>, <Field>)`: appends one record to the development
//!   telemetry ring through `Pulse::Capture`.
//! - `Drained() -> Vec<Entry>`: takes every captured record, oldest first,
//!   through `Pulse::Drained`.
//! - `Line(<Record>, <Field>)`: captures the record and prints
//!   `Evidential::Text` on stdout.
//! - `Detail(<Record>, <Field>)`: captures the record and prints
//!   `Evidential::Nested`, indented, on stdout.
//! - `Warn(<Subject>, <Record>, <Detail>)`: captures `<Subject>` and `<Detail>`
//!   and prints `Evidential::Refused` on stderr.
//! - `MUST` render every record through the shared `Evidential` grammar, so
//!   Maintain and the other Elements spell a record the same way.
//!
//! ## Limits
//!
//! - Does not own the grammar: `Word`, `Text`, `Nested` and `Refused` live in
//!   `Substrate/Evidential`, and `Evidential::Clean` folds tabs and newlines.
//! - Does not guarantee the ring keeps a record: the ring is bounded and drops
//!   the oldest entry on overflow.
//!
//! Because: one vocabulary below the Elements keeps a new record one variant
//! and every producer's spelling identical.
//!
//! Cohesive mechanism: `Line`, `Detail` and `Warn` capture through `Capture`;
//! splitting them would let a print skip the telemetry ring.

pub mod Phase {
	//! # Report::Phase: the word a dry run and a write share
	//!
	//! ## Contract
	//!
	//! - `Fn(<DryRun>, <Would>, <Did>) -> &'static str`: returns `<Would>` when
	//!   `<DryRun>` is true, `<Did>` otherwise.
	//! - `MUST` return one of the two static spellings the caller passed, so a
	//!   verb cannot build a word the report grammar does not know.
	//!
	//! ## Limits
	//!
	//! - Does not validate `<Would>` or `<Did>`: both are caller-supplied
	//!   `&'static str`.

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

use Evidential::{Nested, Refused, Text, Word};

use Pulse::Entry;

/// Capture one record into the development telemetry ring.
pub fn Capture(Record:Word, Field:&[&str]) { Pulse::Capture(Record, Field); }

/// Take every captured record, oldest first.
pub fn Drained() -> Vec<Entry> { Pulse::Drained() }

/// Print one record.
pub fn Line(Record:Word, Field:&[&str]) {

	Capture(Record, Field);

	println!("{}", Text(Record, Field));
}

/// Print one indented record: a detail of the record above it.
pub fn Detail(Record:Word, Field:&[&str]) {

	Capture(Record, Field);

	println!("{}", Nested(Record, Field));
}

/// Print a non-fatal failure on standard error.
pub fn Warn(Subject:&str, Record:Word, Detail:&str) {

	Capture(Record, &[Subject, Detail]);

	eprintln!("{}", Refused(Subject, Record, Detail));
}
