//! # Derive::Diff::Extract::Derive::Fn: Read every selectable realization in one module.
//!
//! ## Contract
//!
//! - `Fn`: Read every selectable realization in one module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Diff::Extract::Derive`; the parent module owns the shared contract.

use crate::Derive::Diff::Project::Realization;
use crate::Derive::Diff::Project::Receipt;

use crate::Derive::Editor::Parse;

use crate::Derive::Diff::Extract::Read::Extractor::Struct as Extractor;

/// Read every selectable realization in one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text:&str,

	Path:&str,
) -> Result<Vec<Realization::Struct>, Vec<String>> {
	crate::Derive::Editor::Parse::Fn::Fn(Text, Path, Extractor).map(|Each| Each.Records)
}
