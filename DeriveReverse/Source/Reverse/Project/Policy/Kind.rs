//! # DeriveReverse::Reverse::Project::Policy::Kind: one authored route kind override for a route key.
//!
//! ## Contract
//!
//! - `PolicyKindRow`: one authored route kind override for a route key, with
//!   its reason.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Policy`; the parent module
//!   owns the shared contract.

/// One authored route kind override for a route key.
#[derive(Debug, Clone)]
pub struct PolicyKindRow {
	/// The route kinds (`Notification`, `Request`, or both).
	pub Kinds: Vec<String>,

	/// Why the kind is authored instead of derived.
	pub Reason: String,
}

/// Validates one PolicyKindRow row: Reason is required.
pub fn Validate_PolicyKindRow(Body: &PolicyKindRow) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveReversePolicyKindRow: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveReversePolicyKindRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	PolicyKindRowKind,
	"DeriveReversePolicyKindRow",
	PolicyKindRow,
	Columns = ["Kinds", "Reason"],
	Validate = Validate_PolicyKindRow
);

/// Canonical Container row for one PolicyKindRow.
pub type PolicyKindRowContainer = Carrier::Row<PolicyKindRowKind>;

impl PolicyKindRow {
	/// Wraps this PolicyKindRow row as one canonical Container row.
	pub fn As_Container(&self) -> PolicyKindRowContainer {
		PolicyKindRowContainer::From_Body(
			format!("DeriveReversePolicyKindRow:{}", self.Reason),
			self.clone(),
		)
	}
}
