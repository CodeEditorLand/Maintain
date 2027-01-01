//! # DeriveReverse::Reverse::Extract::Row::KeyGroup: one `RouteKeyGroups` entry.
//!
//! ## Contract
//!
//! - `RowKeyGroup`: one `RouteKeyGroups` entry: a reason and the keys it
//!   allowlists.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns
//!   the shared contract.

/// One `RouteKeyGroups` entry: a reason and the keys it allowlists.
#[derive(serde::Deserialize, Clone)]
pub struct RowKeyGroup {
	pub Reason: String,

	pub Keys: Vec<String>,
}

/// Validates one RowKeyGroup row: Reason is required.
pub fn Validate_RowKeyGroup(Body: &RowKeyGroup) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveReverseRowKeyGroup: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveReverseRowKeyGroup Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RowKeyGroupKind,
	"DeriveReverseRowKeyGroup",
	RowKeyGroup,
	Columns = ["Reason", "Keys"],
	Validate = Validate_RowKeyGroup
);

/// Canonical Container row for one RowKeyGroup.
pub type RowKeyGroupContainer = Carrier::Row<RowKeyGroupKind>;

impl RowKeyGroup {
	/// Wraps this RowKeyGroup row as one canonical Container row.
	pub fn As_Container(&self) -> RowKeyGroupContainer {
		RowKeyGroupContainer::From_Body(
			format!("DeriveReverseRowKeyGroup:{}", self.Reason),
			self.clone(),
		)
	}
}
