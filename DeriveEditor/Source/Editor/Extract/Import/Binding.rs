//! # DeriveEditor::Editor::Extract::Import::Binding: One imported binding from another module.
//!
//! ## Contract
//!
//! - `ImportBinding`: the specifier as written, the imported or local name, and
//!   the kind of binding that takes it.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// One imported binding from another module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportBinding {
	/// The specifier as written, e.g. `./position`.
	pub From: String,

	/// The imported name for a named import, or the local binding name for a
	/// default or namespace import.
	pub Name: String,

	/// How the binding is taken from the target module.
	pub Kind: Kind,
}

/// Validates one ImportBinding row: Name is required.
pub fn Validate_ImportBinding(Body: &ImportBinding) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorImportBinding: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorImportBinding Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ImportBindingKind,
	"DeriveEditorImportBinding",
	ImportBinding,
	Columns = ["From", "Name", "Kind"],
	Validate = Validate_ImportBinding
);

/// Canonical Container row for one ImportBinding.
pub type ImportBindingContainer = Carrier::Row<ImportBindingKind>;

impl ImportBinding {
	/// Wraps this ImportBinding row as one canonical Container row.
	pub fn As_Container(&self) -> ImportBindingContainer {
		ImportBindingContainer::From_Body(
			format!("DeriveEditorImportBinding:{}", self.Name),
			self.clone(),
		)
	}
}

use crate::Editor::Extract::Import::Kind::ImportKindEnum as Kind;
