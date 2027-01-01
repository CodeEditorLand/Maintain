//! # Derive::Diff::Extract::Derive::Fn: Read every selectable realization in one module.
//!
//! ## Contract
//!
//! - `Fn`: Read every selectable realization in one module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Derive`; the parent module owns the
//!   shared contract.

/// Read every selectable realization in one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Vec<Realization::ProjectRealization>, Vec<String>> {
	::DeriveEditor::Editor::Parse::Fn::Fn(Text, Path, Extractor)
		.map(|Each| Each.Records)
}

use ::DeriveEditor::Editor::Parse;

use crate::Diff::{
	Extract::Read::Extractor::ReadExtractorRow as Extractor,
	Project::Realization,
};
