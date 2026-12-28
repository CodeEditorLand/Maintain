//! # LibraryMaintain::Fixture::Environment::Poison::Apply::Poison_Append_Whitespace: appended whitespace leaves facts unchanged
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: appends whitespace
//!   lines to the pinned module text and requires the extracted facts to match.
//!
//! ## Limits
//!
//! - Ignores the store path; reads only the pinned source module.

/// Appended whitespace (cosmetic: facts must stay equal).
pub fn Fn(_StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {

	Cosmetic::Fn(SourceRoot, "append-whitespace", |Text| {
		format!("{Text}\n   \n\t\n")
	})
}

use std::path::Path;

use crate::Fixture::Environment::Cosmetic::Cosmetic;
