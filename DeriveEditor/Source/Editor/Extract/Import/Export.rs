//! # DeriveEditor::Editor::Extract::Import::Export: the exported types of one module
//!
//! ## Contract
//!
//! - `ImportExport`: the exported class and enum names a module declares or
//!   exports by name, the class or enum name its default export stands for, the
//!   named re-exports it forwards, and the specifiers it re-exports wholesale.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Import`; the parent module
//!   owns the shared contract.

/// The exported types of one module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportExport {
	/// The class and enum names this module exports by name.
	pub Class: Vec<String>,

	/// The class or enum name this module exports as default, when the default
	/// export names one.
	pub Default: Option<String>,

	/// Named re-exports in source order.
	pub Named: Vec<Reexport>,

	/// The specifiers of `export * from '...'` declarations in source order.
	pub All: Vec<String>,
}

// Canonical DeriveEditorImportExport Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ImportExportKind,
	"DeriveEditorImportExport",
	ImportExport,
	Columns = ["Class", "Default", "Named", "All"]
);

/// Canonical Container row for one ImportExport.
pub type ImportExportContainer = Carrier::Row<ImportExportKind>;

impl ImportExport {
	/// Wraps this ImportExport row as one canonical Container row.
	pub fn As_Container(&self) -> ImportExportContainer {
		ImportExportContainer::From_Body(
			String::from("DeriveEditorImportExport"),
			self.clone(),
		)
	}
}

use crate::Editor::Extract::Import::Reexport::ImportReexport as Reexport;
