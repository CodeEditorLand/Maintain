//! # Derive::Command::Extract::Fn: Read one module's registration facts.
//!
//! ## Contract
//!
//! - `Fn`: Read one module's registration facts.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Command::Extract`; the parent module owns the shared
//!   contract.

/// Read one module's registration facts.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text:&str,

	Path:&str,
) -> Result<crate::Command::Project::Extraction::Struct, Vec<String>> {
	::DeriveEditor::Editor::Parse::Fn::Fn(Text, Path, Extractor)
}

use crate::{
	Command::{
		Extract::{Extractor::Struct as Extractor, Text::Fn as Text},
		Project::{Contribution, Extraction, Registration},
	},
};

use ::DeriveEditor::Editor::Parse;
