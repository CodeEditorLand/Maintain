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
pub fn Fn(Text:&str, Path:&str) -> Result<Receipt::Struct, Vec<String>> {
	let Each = Parse::Fn::Fn(Text, Path, Extractor)?;

	let Recognized = Each.Records.len() as u32;

	Ok(Receipt::Struct {
		Candidate:Each.Candidate,

		Recognized,

		Unsupported:Each.Candidate.saturating_sub(Recognized),
	})
}

use crate::Derive::Editor::Parse;
use crate::Derive::Registration::Extract::Extractor::Struct as Extractor;
use crate::Derive::Registration::Project::Receipt;
