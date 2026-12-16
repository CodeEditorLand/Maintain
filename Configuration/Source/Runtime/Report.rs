//! # Runtime::Report: the record vocabulary and the tab join
//!
//! ## What this is
//!
//! One enum naming every record a verb may print, and the three functions
//! that print one: `Line` for a record, `Detail` for its indented form, and
//! `Warn` for a non-fatal failure on standard error.
//!
//! ## Why it exists
//!
//! The output standard fixes the grammar; a grammar with a name table in
//! every module is a grammar that drifts. The vocabulary is one enum, so a
//! new record is one variant, the spelling is the variant's own `Name`, and
//! the inventory can be regenerated against the same list.
//!
//! The join is here too. A caller passes fields, never a format string, so
//! no module can invent a separator, a two-space indent or a second spelling
//! of a record.
//!
//! ## What it refuses
//!
//! - A format string: a caller passes fields, and the join is here.
//! - A second spelling: the record word is the enum's own `Name`.
//! - A tab or a newline in a field: `Clean` folds both to a space before the
//!   join, so one record is always one line.
//! - A prose line outside `note`: a sentence is a `note` record, not a
//!   `println!` of its own.
//!
//! Implementation detail: `Name`, `Clean` and `Join` are the vocabulary's
//! own, used by `Text`, `Nested` and `Refused`, which `Line`, `Detail` and
//! `Warn` print.

pub mod Phase;

/// Every record a verb may print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
	Kind,

	Write,

	Changed,

	Skipped,

	Repository,

	Branch,

	Upstream,

	Ahead,

	Behind,

	Changes,

	Submodule,

	Pass,

	Fail,

	Skip,

	Missing,

	Plan,

	Moved,

	Note,

	Warn,

	Done,

	Summary,

	Total,

	Transfer,

	Telemetry,

	Environment,

	Forks,

	Save,

	Commit,

	Section,
}

impl Word {
	/// The record's own spelling: one lowercase word.
	pub fn Name(&self) -> &'static str {
		match self {
			Word::Kind => "kind",

			Word::Write => "write",

			Word::Changed => "changed",

			Word::Skipped => "skipped",

			Word::Repository => "repo",

			Word::Branch => "branch",

			Word::Upstream => "upstream",

			Word::Ahead => "ahead",

			Word::Behind => "behind",

			Word::Changes => "changes",

			Word::Submodule => "submodule",

			Word::Pass => "pass",

			Word::Fail => "fail",

			Word::Skip => "skip",

			Word::Missing => "missing",

			Word::Plan => "plan",

			Word::Moved => "moved",

			Word::Note => "note",

			Word::Warn => "warn",

			Word::Done => "done",

			Word::Summary => "summary",

			Word::Total => "total",

			Word::Transfer => "transfer",

			Word::Telemetry => "telemetry",

			Word::Environment => "environment",

			Word::Forks => "forks",

			Word::Save => "save",

			Word::Commit => "commit",

			Word::Section => "section",
		}
	}
}

/// Render one record as the line `Line` prints.
///
/// A parallel pass builds its block in a worker and prints it in tree order, so
/// the join has to be reachable as a value, not only as a side effect.
pub fn Text(Record:Word, Fields:&[&str]) -> String {
	Join(Record.Name(), Fields)
}

/// Render one indented record as the line `Detail` prints.
pub fn Nested(Record:Word, Fields:&[&str]) -> String {
	format!("	{}", Join(Record.Name(), Fields))
}

/// Render a non-fatal failure as the line `Warn` prints.
pub fn Refused(Subject:&str, Record:Word, Detail:&str) -> String {
	format!(
		"{}	{}	{}	{}",
		Word::Warn.Name(),
		Clean(Subject),
		Record.Name(),
		Clean(Detail)
	)
}

/// Print one record.
pub fn Line(Record:Word, Fields:&[&str]) {
	println!("{}", Text(Record, Fields));
}

/// Print one indented record: a detail of the record above it.
pub fn Detail(Record:Word, Fields:&[&str]) {
	println!("{}", Nested(Record, Fields));
}

/// Print a non-fatal failure on standard error.
pub fn Warn(Subject:&str, Record:Word, Detail:&str) {
	eprintln!("{}", Refused(Subject, Record, Detail));
}

/// Join a record and its fields with tabs.
fn Join(Record:&str, Fields:&[&str]) -> String {
	let mut Out = String::from(Record);

	for Field in Fields {
		Out.push('\t');

		Out.push_str(&Clean(Field));
	}

	Out
}

/// Fold the two characters that would break the one-line record.
fn Clean(Value:&str) -> String { Value.replace(['\t', '\n'], " ") }
