//! # Format::Outcome: the record of one pass over one file
//!
//! ## Contract
//!
//! - `Struct`: one file, the pass that read it, whether it rewrote the file,
//!   and whether it skipped it.
//! - `Struct::Changed(Target)`, `Struct::Unchanged(Target)` and
//!   `Struct::Skipped(Target)`: the three outcomes of one pass over one target
//!   file, so no pass spells the record fields itself.
//! - `MUST` record one outcome per file rather than fold it into a count
//!   (mechanism: `Path` and `Kind` identify the file and pass).
//! - Refuses a message, a duration and a count: the fields are `PathBuf`,
//!   `Kind::Enum` and two `bool`s (mechanism: type).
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

use std::path::PathBuf;

/// The record of one pass over one file.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The file the pass read.
	pub Path:PathBuf,

	/// The pass that read it.
	pub Kind:crate::Format::Kind::Enum,

	/// Whether the pass rewrote the file.
	pub Changed:bool,

	/// Whether the pass left the file alone because it is not its text.
	pub Skipped:bool,
}

impl Struct {

	/// The record of a pass that rewrote the file.
	pub fn Changed(Target:&crate::Format::Target::Struct) -> Self {
		Self {
			Changed:true,

			Kind:Target.Kind,

			Path:Target.Path.clone(),

			Skipped:false,
		}
	}

	/// The record of a pass that found nothing to change.
	pub fn Unchanged(Target:&crate::Format::Target::Struct) -> Self {
		Self {
			Changed:false,

			Kind:Target.Kind,

			Path:Target.Path.clone(),

			Skipped:false,
		}
	}

	/// The record of a pass that left a file alone.
	pub fn Skipped(Target:&crate::Format::Target::Struct) -> Self {
		Self {
			Changed:false,

			Kind:Target.Kind,

			Path:Target.Path.clone(),

			Skipped:true,
		}
	}
}
