//! # DeriveReverse::Reverse::Extract::Row::LegacyGroup: one `LegacyAliasGroups` entry.
//!
//! ## Contract
//!
//! - `RowLegacyGroup`: one `LegacyAliasGroups` entry.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Extract::Row`; the parent module owns
//!   the shared contract.

/// One `LegacyAliasGroups` entry.
#[derive(serde::Deserialize, Clone)]
pub struct RowLegacyGroup {
	pub Methods: Vec<String>,

	pub Reason: String,
}

/// Validates one RowLegacyGroup row: Reason is required.
pub fn Validate_RowLegacyGroup(Body: &RowLegacyGroup) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveReverseRowLegacyGroup: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveReverseRowLegacyGroup Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RowLegacyGroupKind,
	"DeriveReverseRowLegacyGroup",
	RowLegacyGroup,
	Columns = ["Methods", "Reason"],
	Validate = Validate_RowLegacyGroup
);

/// Canonical Container row for one RowLegacyGroup.
pub type RowLegacyGroupContainer = Carrier::Row<RowLegacyGroupKind>;

impl RowLegacyGroup {
	/// Wraps this RowLegacyGroup row as one canonical Container row.
	pub fn As_Container(&self) -> RowLegacyGroupContainer {
		RowLegacyGroupContainer::From_Body(
			format!("DeriveReverseRowLegacyGroup:{}", self.Reason),
			self.clone(),
		)
	}
}
