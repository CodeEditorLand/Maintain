//! # DeriveEditor::Editor::Extract::Import::ReadBindings: every import binding of one module
//!
//! ## Contract
//!
//! - `Fn(Text, Path) -> Result<Vec<Binding>, Vec<String>>`: returns every
//!   named, default and namespace import binding of one module in source order.
//!
//! ## Limits
//!
//! - Does not resolve a namespace binding's members; `Usage` reports the
//!   `Local.Member` reads that name a type through it.

/// Every import binding of one module in source order.
///
/// # Errors
///
/// Returns `Err` with the parser diagnostics when `Text` does not parse, as
/// reported by `Editor::Parse::Fn::Fn`.
pub fn Fn(Text: &str, Path: &str) -> Result<Vec<Binding>, Vec<String>> {
	crate::Editor::Parse::Fn::Fn(Text, Path, Bindings)
}

use crate::Editor::Extract::Import::{
	Binding::ImportBinding as Binding,
	Bindings::ImportBindings as Bindings,
};
