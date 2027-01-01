//! # Derive::Registration::Extract::Fn: Read every service registration in one module.
//!
//! ## Contract
//!
//! - `Fn`: Read every service registration in one module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Registration::Extract`; the parent module owns the
//!   shared contract.

/// Read every service registration in one module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(
	Text: &str,

	Path: &str,
) -> Result<Vec<Service::ProjectService>, Vec<String>> {
	Parse::Fn::Fn(Text, Path, Extractor).map(|Each| Each.Records)
}

use ::DeriveEditor::Editor::Parse;

use crate::Registration::{
	Extract::Extractor::ExtractExtractorRowType as Extractor,
	Project::Service,
};
