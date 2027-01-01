//! # DeriveReverse::Reverse::Extract::Row::KindRow: one `RouteKindOverrides` route row.
//!
//! ## Contract
//!
//! - `RowKindRow`: one `RouteKindOverrides` route row.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns
//!   the shared contract.

/// One `RouteKindOverrides` route row.
#[derive(serde::Deserialize, Clone)]
pub struct RowKindRow {
	pub Key: String,

	pub Kinds: Vec<String>,
}

/// Validates one RowKindRow row: Key is required.
pub fn Validate_RowKindRow(Body: &RowKindRow) -> Result<(), String> {
	if Body.Key.trim().is_empty() {
		return Err(String::from("DeriveReverseRowKindRow: Key is required"));
	}

	Ok(())
}

// Canonical DeriveReverseRowKindRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RowKindRowKind,
	"DeriveReverseRowKindRow",
	RowKindRow,
	Columns = ["Key", "Kinds"],
	Validate = Validate_RowKindRow
);

/// Canonical Container row for one RowKindRow.
pub type RowKindRowContainer = Carrier::Row<RowKindRowKind>;

impl RowKindRow {
	/// Wraps this RowKindRow row as one canonical Container row.
	pub fn As_Container(&self) -> RowKindRowContainer {
		RowKindRowContainer::From_Body(
			format!("DeriveReverseRowKindRow:{}", self.Key),
			self.clone(),
		)
	}
}
