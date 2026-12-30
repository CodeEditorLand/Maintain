//! # DeriveEditor::Editor::Extract::Import::Binding: One imported binding from another module.
//!
//! ## Contract
//!
//! - `Struct`: the specifier as written, the imported or local name, and the
//!   kind of binding that takes it.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// One imported binding from another module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The specifier as written, e.g. `./position`.
	pub From:String,

	/// The imported name for a named import, or the local binding name for a
	/// default or namespace import.
	pub Name:String,

	/// How the binding is taken from the target module.
	pub Kind:Kind,
}

use crate::Editor::Extract::Import::Kind::Enum as Kind;
