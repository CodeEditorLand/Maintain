//! # Implementation::Record::Table::RestSurfaceRow: The Rest surface fact row.
//!
//! ## Contract
//!
//! - `TableRestSurfaceRow`: The Rest surface fact row.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Table`; the parent module owns the
//!   shared contract.

/// The Rest surface fact row.
#[derive(Deserialize, Clone)]
pub struct TableRestSurfaceRow {
	/// The surface id.
	pub ID: String,

	/// The plane.
	pub Plane: String,

	/// The mechanism.
	pub Mechanism: String,

	/// The fact status.
	pub Status: String,

	/// The derivation.
	pub Derivation: String,
}

/// Validates one TableRestSurfaceRow row: ID is required.
pub fn Validate_TableRestSurfaceRow(
	Body: &TableRestSurfaceRow,
) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from(
			"ImplementationTableRestSurfaceRow: ID is required",
		));
	}

	Ok(())
}

// Canonical ImplementationTableRestSurfaceRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	TableRestSurfaceRowKind,
	"ImplementationTableRestSurfaceRow",
	TableRestSurfaceRow,
	Columns = ["ID", "Plane", "Mechanism", "Status", "Derivation"],
	Validate = Validate_TableRestSurfaceRow
);

/// Canonical Container row for one TableRestSurfaceRow.
pub type TableRestSurfaceRowContainer = Carrier::Row<TableRestSurfaceRowKind>;

impl TableRestSurfaceRow {
	/// Wraps this TableRestSurfaceRow row as one canonical Container row.
	pub fn As_Container(&self) -> TableRestSurfaceRowContainer {
		TableRestSurfaceRowContainer::From_Body(
			format!("ImplementationTableRestSurfaceRow:{}", self.ID),
			self.clone(),
		)
	}
}

use serde::Deserialize;
