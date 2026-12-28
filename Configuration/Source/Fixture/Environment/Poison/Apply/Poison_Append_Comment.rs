//! # LibraryMaintain::Fixture::Environment::Poison::Apply::Poison_Append_Comment: an appended comment leaves facts unchanged
//!
//! ## Contract
//!
//! - `Fn(<StorePath>, <SourceRoot>) -> Result<(), String>`: appends a comment
//!   line to the pinned module text and requires the extracted facts to match.
//!
//! ## Limits
//!
//! - Ignores the store path; reads only the pinned source module.

/// Appended comment line (cosmetic: facts must stay equal).
pub fn Fn(_StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {

	Cosmetic::Fn(SourceRoot, "append-comment", |Text| {
		format!("{Text}\n// cosmetic poison: comment only\n")
	})
}

use std::path::Path;

use crate::Fixture::Environment::Cosmetic::Cosmetic;
