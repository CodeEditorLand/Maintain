//! # Derive::Registration::Extract::Receipt: Count what one pass saw, read, and could not read.
//!
//! ## Contract
//!
//! - `Fn`: Count what one pass saw, read, and could not read.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract`; the parent module owns the
//!   shared contract.

/// Count what one pass saw, read, and could not read.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Receipt::ProjectReceiptRowType, Vec<String>> {
	let Each = Parse::Fn::Fn(Text, Path, Extractor)?;

	let Recognized = Each.Records.len() as u32;

	Ok(Receipt::ProjectReceiptRowType {
		Candidate: Each.Candidate,

		Recognized,

		Unsupported: Each.Candidate.saturating_sub(Recognized),
	})
}

use ::DeriveEditor::Editor::Parse;

use crate::Registration::{
	Extract::Extractor::ExtractExtractorRowType as Extractor,
	Project::Receipt,
};
