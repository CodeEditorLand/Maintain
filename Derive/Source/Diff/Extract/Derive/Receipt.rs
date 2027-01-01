//! # Derive::Diff::Extract::Derive::Receipt: Count what one pass saw and what it could read.
//!
//! ## Contract
//!
//! - `Fn`: Count what one pass saw and what it could read.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Derive`; the parent module owns the
//!   shared contract.

/// Count what one pass saw and what it could read.
///
/// Coverage is counted at the **member** level, so a factory with four members
/// of which one is unreadable reports `4 / 3 / 1` - not "everything is fine"
/// because the declaration was found.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Receipt::ProjectReceiptRow, Vec<String>> {
	let Each = ::DeriveEditor::Editor::Parse::Fn::Fn(Text, Path, Extractor)?;

	let Recognized = Each.Records.len() as u32;

	Ok(Receipt::ProjectReceiptRow {
		Candidate: Each.Candidate,

		Recognized,

		Unsupported: Each.Candidate.saturating_sub(Recognized),
	})
}

use ::DeriveEditor::Editor::Parse;

use crate::Diff::{
	Extract::Read::Extractor::ReadExtractorRow as Extractor,
	Project::Receipt,
};
