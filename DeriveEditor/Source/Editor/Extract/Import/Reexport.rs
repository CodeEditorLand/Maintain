//! # DeriveEditor::Editor::Extract::Import::Reexport: one named re-export of a module.
//!
//! ## Contract
//!
//! - `ImportReexport`: the exported name, the local or target name it stands
//!   for, and the specifier it comes from (`None` for a local `export { Name
//!   }`).
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// One named re-export of a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportReexport {
	/// The name this module exports.
	pub Exported: String,

	/// The name in the target module, or in this module when `From` is `None`.
	pub Local: String,

	/// The specifier re-exported from, or `None` for a local named export.
	pub From: Option<String>,
}

/// Validates one ImportReexport row: Exported is required.
pub fn Validate_ImportReexport(Body: &ImportReexport) -> Result<(), String> {
	if Body.Exported.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorImportReexport: Exported is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorImportReexport Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ImportReexportKind,
	"DeriveEditorImportReexport",
	ImportReexport,
	Columns = ["Exported", "Local", "From"],
	Validate = Validate_ImportReexport
);

/// Canonical Container row for one ImportReexport.
pub type ImportReexportContainer = Carrier::Row<ImportReexportKind>;

impl ImportReexport {
	/// Wraps this ImportReexport row as one canonical Container row.
	pub fn As_Container(&self) -> ImportReexportContainer {
		ImportReexportContainer::From_Body(
			format!("DeriveEditorImportReexport:{}", self.Exported),
			self.clone(),
		)
	}
}
