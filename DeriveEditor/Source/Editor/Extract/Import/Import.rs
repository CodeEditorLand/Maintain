//! # DeriveEditor::Editor::Extract::Import::Import: One named import from another module.
//!
//! ## Contract
//!
//! - `Struct`: One named import from another module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module owns the
//!   shared contract.

/// One named import from another module.
pub struct Struct {
	/// The specifier as written, e.g. `./position`.
	pub From:String,

	/// The imported name, e.g. `Position`.
	pub Name:String,
}
