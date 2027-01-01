//! # DeriveReverse::Reverse::Extract::Row::BindingGroup: one `RouteBindings` group.
//!
//! ## Contract
//!
//! - `RowBindingGroup`: one `RouteBindings` group: a reason and the authored
//!   targets it covers.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns
//!   the shared contract.

/// One `RouteBindings` group: a reason and the authored targets it covers.
#[derive(serde::Deserialize, Clone)]
pub struct RowBindingGroup {
	pub Reason: String,

	pub Routes: Vec<BindingRow>,
}

/// Validates one RowBindingGroup row: Reason is required.
pub fn Validate_RowBindingGroup(Body: &RowBindingGroup) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveReverseRowBindingGroup: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveReverseRowBindingGroup Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RowBindingGroupKind,
	"DeriveReverseRowBindingGroup",
	RowBindingGroup,
	Columns = ["Reason", "Routes"],
	Validate = Validate_RowBindingGroup
);

/// Canonical Container row for one RowBindingGroup.
pub type RowBindingGroupContainer = Carrier::Row<RowBindingGroupKind>;

impl RowBindingGroup {
	/// Wraps this RowBindingGroup row as one canonical Container row.
	pub fn As_Container(&self) -> RowBindingGroupContainer {
		RowBindingGroupContainer::From_Body(
			format!("DeriveReverseRowBindingGroup:{}", self.Reason),
			self.clone(),
		)
	}
}

use crate::Reverse::Extract::Row::BindingRow::RowBindingRow as BindingRow;
