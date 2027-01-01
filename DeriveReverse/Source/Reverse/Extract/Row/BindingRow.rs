//! # DeriveReverse::Reverse::Extract::Row::BindingRow: one `RouteBindings` route row.
//!
//! ## Contract
//!
//! - `RowBindingRow`: one `RouteBindings` route row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns
//!   the shared contract.

/// One `RouteBindings` route row.
#[derive(serde::Deserialize, Clone)]
pub struct RowBindingRow {
	pub Key: String,

	pub Shape: String,

	pub Proxy: String,
}

/// Validates one RowBindingRow row: Key is required.
pub fn Validate_RowBindingRow(Body: &RowBindingRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from(
			"DeriveReverseRowBindingRow: Key is required",
		));
	}

	Ok(())
}

// Canonical DeriveReverseRowBindingRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RowBindingRowKind,
	"DeriveReverseRowBindingRow",
	RowBindingRow,
	Columns = ["Key", "Shape", "Proxy"],
	Validate = Validate_RowBindingRow
);

/// Canonical Container row for one RowBindingRow.
pub type RowBindingRowContainer = Carrier::Row<RowBindingRowKind>;

impl RowBindingRow {
	/// Wraps this RowBindingRow row as one canonical Container row.
	pub fn As_Container(&self) -> RowBindingRowContainer {
		RowBindingRowContainer::From_Body(
			format!("DeriveReverseRowBindingRow:{}", self.Key),
			self.clone(),
		)
	}
}
