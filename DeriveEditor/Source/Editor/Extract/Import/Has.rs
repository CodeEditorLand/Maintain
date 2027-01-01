//! # DeriveEditor::Editor::Extract::Import::Has: Whether one module declares a class with this name.
//!
//! ## Contract
//!
//! - `Fn`: Whether one module declares a class with this name.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// Whether one module declares a class with this name.
///
/// An import may name an interface, a constant or a function. Only a class can
/// be projected, and this answers that question without making a failed
/// projection look like a broken module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, as reported by
/// `Editor::Parse::Fn::Fn`.
pub fn Fn(Text: &str, Path: &str, Type: &str) -> Result<bool, Vec<String>> {
	crate::Editor::Parse::Fn::Fn(Text, Path, Probe { Type })
}

use crate::Editor::Extract::Import::Probe::ImportProbe as Probe;
