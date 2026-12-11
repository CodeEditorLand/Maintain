//! # Repository::Run::Label: the word a report uses for a change
//!
//! ## What this is
//!
//! The one lowercase word each `Change::Kind` prints in a status block.
//!
//! ## Why it exists
//!
//! A change kind is a closed set; the word is the set's spelling, not a
//! formatting decision. Keeping the table beside the rendering means a new
//! kind is one match arm the compiler insists on.
//!
//! ## What it refuses
//!
//! - A free-form label: the caller passes a kind, and every arm is named.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::Repository::Change::Kind;

/// The word a report uses for a change.
pub fn Fn(Change:&Kind::Enum) -> &'static str {
	match Change {
		Kind::Enum::Added => "added",

		Kind::Enum::Modified => "modified",

		Kind::Enum::Deleted => "deleted",

		Kind::Enum::Renamed => "renamed",

		Kind::Enum::Untracked => "untracked",

		Kind::Enum::Conflicted => "conflicted",
	}
}
