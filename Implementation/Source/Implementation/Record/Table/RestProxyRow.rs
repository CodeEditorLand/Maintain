//! # Implementation::Record::Table::RestProxyRow: The Rest proxy fact row.
//!
//! ## Contract
//!
//! - `TableRestProxyRow`: The Rest proxy fact row.
//!
//! ## Limits
//!
//! - One leaf of `Implementation::Record::Table`; the parent module owns the
//!   shared contract.

/// The Rest proxy fact row.
#[derive(Deserialize, Clone)]
pub struct TableRestProxyRow {
	/// The proxy id.
	pub ID: String,

	/// The interface name.
	pub Interface: String,

	/// The declaring module.
	pub Module: String,

	/// The side.
	pub Side: String,

	/// The derivation.
	pub Derivation: String,
}

/// Validates one TableRestProxyRow row: ID is required.
pub fn Validate_TableRestProxyRow(
	Body: &TableRestProxyRow,
) -> Result<(), String> {
	if Body.ID.trim().is_empty() {
		return Err(String::from(
			"ImplementationTableRestProxyRow: ID is required",
		));
	}

	Ok(())
}

// Canonical ImplementationTableRestProxyRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	TableRestProxyRowKind,
	"ImplementationTableRestProxyRow",
	TableRestProxyRow,
	Columns = ["ID", "Interface", "Module", "Side", "Derivation"],
	Validate = Validate_TableRestProxyRow
);

/// Canonical Container row for one TableRestProxyRow.
pub type TableRestProxyRowContainer = Carrier::Row<TableRestProxyRowKind>;

impl TableRestProxyRow {
	/// Wraps this TableRestProxyRow row as one canonical Container row.
	pub fn As_Container(&self) -> TableRestProxyRowContainer {
		TableRestProxyRowContainer::From_Body(
			format!("ImplementationTableRestProxyRow:{}", self.ID),
			self.clone(),
		)
	}
}

use serde::Deserialize;
