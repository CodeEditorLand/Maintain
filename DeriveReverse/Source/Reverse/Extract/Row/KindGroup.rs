//! # DeriveReverse::Reverse::Extract::Row::KindGroup: one `RouteKindOverrides` group.
//!
//! ## Contract
//!
//! - `RowKindGroup`: one `RouteKindOverrides` group: a reason and the authored
//!   kinds it covers.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns
//!   the shared contract.

/// One `RouteKindOverrides` group: a reason and the authored kinds it covers.
#[derive(serde::Deserialize, Clone)]
pub struct RowKindGroup {
	pub Reason: String,

	pub Routes: Vec<KindRow>,
}

/// Validates one RowKindGroup row: Reason is required.
pub fn Validate_RowKindGroup(Body: &RowKindGroup) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveReverseRowKindGroup: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveReverseRowKindGroup Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RowKindGroupKind,
	"DeriveReverseRowKindGroup",
	RowKindGroup,
	Columns = ["Reason", "Routes"],
	Validate = Validate_RowKindGroup
);

/// Canonical Container row for one RowKindGroup.
pub type RowKindGroupContainer = Carrier::Row<RowKindGroupKind>;

impl RowKindGroup {
	/// Wraps this RowKindGroup row as one canonical Container row.
	pub fn As_Container(&self) -> RowKindGroupContainer {
		RowKindGroupContainer::From_Body(
			format!("DeriveReverseRowKindGroup:{}", self.Reason),
			self.clone(),
		)
	}
}

use crate::Reverse::Extract::Row::KindRow::RowKindRow as KindRow;
