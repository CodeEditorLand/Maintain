//! # Implementation::Record::Document::Source: One source table or fact the ledger reads.
//!
//! ## Contract
//!
//! - `DocumentSourceRow`: One source table or fact the ledger reads.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Document`; the parent module owns the
//!   shared contract.

/// One source table or fact the ledger reads.
#[derive(Clone, Serialize)]
pub struct DocumentSourceRow {
	/// Stable source identifier.
	pub ID: String,

	/// The source family (`RestFact`, `GeneratedTable`, ...).
	pub Kind: String,

	/// The repository-relative path.
	pub Path: String,

	/// The row count read from the source.
	pub Rows: usize,

	/// What the ledger does with the source.
	pub Role: String,
}

/// Validates one DocumentSourceRow row: ID is required.
pub fn Validate_DocumentSourceRow(
	Body: &DocumentSourceRow,
) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from(
			"ImplementationDocumentSourceRow: ID is required",
		));
	}

	Ok(())
}

// Canonical ImplementationDocumentSourceRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DocumentSourceRowKind,
	"ImplementationDocumentSourceRow",
	DocumentSourceRow,
	Columns = ["ID", "Kind", "Path", "Rows", "Role"],
	Validate = Validate_DocumentSourceRow
);

/// Canonical Container row for one DocumentSourceRow.
pub type DocumentSourceRowContainer = Carrier::Row<DocumentSourceRowKind>;

impl DocumentSourceRow {
	/// Wraps this DocumentSourceRow row as one canonical Container row.
	pub fn As_Container(&self) -> DocumentSourceRowContainer {
		DocumentSourceRowContainer::From_Body(
			format!("ImplementationDocumentSourceRow:{}", self.ID),
			self.clone(),
		)
	}
}

use serde::Serialize;
