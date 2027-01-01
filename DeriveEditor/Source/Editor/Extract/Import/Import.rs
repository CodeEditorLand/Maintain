//! # DeriveEditor::Editor::Extract::Import::Import: One named import from another module.
//!
//! ## Contract
//!
//! - `ImportImport`: One named import from another module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// One named import from another module.
#[derive(Clone)]
pub struct ImportImport {
	/// The specifier as written, e.g. `./position`.
	pub From: String,

	/// The imported name, e.g. `Position`.
	pub Name: String,
}

/// Validates one ImportImport row: Name is required.
pub fn Validate_ImportImport(Body: &ImportImport) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("DeriveEditorImportImport: Name is required"));
	}

	Ok(())
}

// Canonical DeriveEditorImportImport Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ImportImportKind,
	"DeriveEditorImportImport",
	ImportImport,
	Columns = ["From", "Name"],
	Validate = Validate_ImportImport
);

/// Canonical Container row for one ImportImport.
pub type ImportImportContainer = Carrier::Row<ImportImportKind>;

impl ImportImport {
	/// Wraps this ImportImport row as one canonical Container row.
	pub fn As_Container(&self) -> ImportImportContainer {
		ImportImportContainer::From_Body(
			format!("DeriveEditorImportImport:{}", self.Name),
			self.clone(),
		)
	}
}
