//! # DeriveEditor::Editor::Extract::Import::Read: The named imports of one module.
//!
//! ## Contract
//!
//! - `Fn`: The named imports of one module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// The named imports of one module.
///
/// Only named imports are reported: a default or namespace import names no
/// type this producer could project, and guessing that the module's single
/// class is the default export would be exactly the kind of assumption the
/// refusal table exists to avoid. `ReadBindings` reports every binding kind,
/// and `Usage` reports the members a namespace binding actually reads, for a
/// caller that resolves the export data before projecting.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(Text: &str, Path: &str) -> Result<Vec<Import>, Vec<String>> {
	crate::Editor::Parse::Fn::Fn(Text, Path, Imports)
}

use crate::Editor::Extract::Import::{
	Import::ImportImport as Import,
	Imports::ImportImports as Imports,
};
