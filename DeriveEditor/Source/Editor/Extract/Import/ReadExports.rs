//! # DeriveEditor::Editor::Extract::Import::ReadExports: the exported types of one module
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Export, Vec<String>>`: returns the exported
//!   class and enum names, the default export's name, and the named and star
//!   re-exports of one module.
//!
//! ## Limits
//!
//! - Does not follow a re-export; the caller resolves each specifier against
//!   the pinned tree.

/// The exported types of one module.
///
/// # Errors
///
/// Returns `Err` with the parser diagnostics when `Text` does not parse, as
/// reported by `Editor::Parse::Fn::Fn`.
pub fn Fn(Text: &str, Path: &str) -> Result<Export, Vec<String>> {
	crate::Editor::Parse::Fn::Fn(Text, Path, Exports)
}

use crate::Editor::Extract::Import::{
	Export::ImportExport as Export,
	Exports::ImportExports as Exports,
};
