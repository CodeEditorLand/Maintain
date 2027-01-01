//! # Implementation::Record::Document::ModuleTree: One derived module tree and its surface coverage.
//!
//! ## Contract
//!
//! - `DocumentModuleTree`: One derived module tree and its surface coverage.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Document`; the parent module owns the
//!   shared contract.

/// One derived module tree and its surface coverage.
#[derive(Clone, Serialize)]
pub struct DocumentModuleTree {
	/// The module name.
	pub Module: String,

	/// The scanned directory.
	pub Directory: String,

	/// The surface family prefix.
	pub Family: String,

	/// The number of implemented surface files.
	pub Implemented: usize,

	/// The unique surface rows with no implemented file.
	pub Missing: usize,

	/// The unique surface rows for the family.
	pub SurfaceRows: usize,

	/// The static note for the tree.
	pub Note: String,
}

/// Validates one DocumentModuleTree row: Family is required.
pub fn Validate_DocumentModuleTree(
	Body: &DocumentModuleTree,
) -> Result<(), String> {
	if Body.Family.trim().is_empty() {
		return Err(String::from(
			"ImplementationDocumentModuleTree: Family is required",
		));
	}

	Ok(())
}

// Canonical ImplementationDocumentModuleTree Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DocumentModuleTreeKind,
	"ImplementationDocumentModuleTree",
	DocumentModuleTree,
	Columns = [
		"Module",
		"Directory",
		"Family",
		"Implemented",
		"Missing",
		"SurfaceRows",
		"Note"
	],
	Validate = Validate_DocumentModuleTree
);

/// Canonical Container row for one DocumentModuleTree.
pub type DocumentModuleTreeContainer = Carrier::Row<DocumentModuleTreeKind>;

impl DocumentModuleTree {
	/// Wraps this DocumentModuleTree row as one canonical Container row.
	pub fn As_Container(&self) -> DocumentModuleTreeContainer {
		DocumentModuleTreeContainer::From_Body(
			format!("ImplementationDocumentModuleTree:{}", self.Family),
			self.clone(),
		)
	}
}

use serde::Serialize;
