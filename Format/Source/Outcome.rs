//! # Format::Outcome: the record of one pass over one file
//!
//! ## Contract
//!
//! - `FormatOutcomeRow`: one file, the pass that read it, whether it rewrote the file,
//!   and whether it skipped it.
//! - `Struct::Changed(Target)`, `Struct::Unchanged(Target)` and
//!   `Struct::Skipped(Target)`: the three outcomes of one pass over one target
//!   file, so no pass spells the record fields itself.
//! - `MUST` record one outcome per file rather than fold it into a count
//!   (mechanism: `Path` and `Kind` identify the file and pass).
//! - Refuses a message, a duration and a count: the fields are `PathBuf`,
//!   `Kind::FormatKindEnum` and two `bool`s (mechanism: type).
//!
//! ## Limits
//!
//! - Does not record why a file was skipped; the reason is the pass's.
//! - Does not enforce that `Changed` and `Skipped` are exclusive; both are
//!   independent booleans.
//! - Does not tally outcomes; counting is the caller's.
//!
//! Because: a run that silently skipped a file it could not read would
//! report nothing changed.

pub mod Changed;

pub mod Unchanged;

pub mod Skipped;

/// The record of one pass over one file.
#[derive(Debug, Clone)]
pub struct FormatOutcomeRow {

	/// The file the pass read.
	pub Path: PathBuf,

	/// The pass that read it.
	pub Kind: crate::Kind::FormatKindEnum,

	/// Whether the pass rewrote the file.
	pub Changed: bool,

	/// Whether the pass left the file alone because it is not its text.
	pub Skipped: bool,
}

// Canonical FormatFormatOutcomeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	FormatOutcomeRowKind,

	"FormatFormatOutcomeRow",

	FormatOutcomeRow,

	Columns = ["Path", "Kind", "Changed", "Skipped"]
);

/// Canonical Container row for one FormatOutcomeRow.
pub type FormatOutcomeRowContainer = Carrier::Row<FormatOutcomeRowKind>;

impl FormatOutcomeRow {

	/// Wraps this FormatOutcomeRow row as one canonical Container row.
	pub fn As_Container(&self) -> FormatOutcomeRowContainer {
		FormatOutcomeRowContainer::From_Body(
			format!("FormatFormatOutcomeRow:{}", self.Changed),

			self.clone(),
		)
	}
}

use std::path::PathBuf;
