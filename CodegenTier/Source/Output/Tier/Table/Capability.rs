//! # CodegenTier::Output::Tier::Table::Capability: one tier-gated capability row
//!
//! ## Contract
//!
//! - `TableCapability`: one tier-gated capability: the property name, its
//!   allowed values and the default (which must be one of the values).

/// One tier-gated capability: the property name, its allowed values and the
/// default (which must be one of the values).
#[derive(Clone)]
pub struct TableCapability {
	/// The capability name, as it appears in the generated `Tier` object.
	pub Name: &'static str,

	/// The allowed tier values for this capability.
	pub Values: &'static [&'static str],

	/// The value used when neither injected tiers nor the environment name
	/// one.
	pub Default: &'static str,
}

/// Validates one TableCapability row: Name is required.
pub fn Validate_TableCapability(Body: &TableCapability) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"CodegenTierTableCapability: Name is required",
		));
	}

	Ok(())
}

// Canonical CodegenTierTableCapability Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	TableCapabilityKind,
	"CodegenTierTableCapability",
	TableCapability,
	Columns = ["Name", "Values", "Default"],
	Validate = Validate_TableCapability
);

/// Canonical Container row for one TableCapability.
pub type TableCapabilityContainer = Carrier::Row<TableCapabilityKind>;

impl TableCapability {
	/// Wraps this TableCapability row as one canonical Container row.
	pub fn As_Container(&self) -> TableCapabilityContainer {
		TableCapabilityContainer::From_Body(
			format!("CodegenTierTableCapability:{}", self.Name),
			self.clone(),
		)
	}
}
