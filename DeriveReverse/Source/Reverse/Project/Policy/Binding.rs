//! # DeriveReverse::Reverse::Project::Policy::Binding: one authored `Shape`/`Proxy` target for a route key.
//!
//! ## Contract
//!
//! - `PolicyBinding`: one authored `Shape`/`Proxy` target for a route key, with
//!   its reason.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Policy`; the parent module
//!   owns the shared contract.

/// One authored `Shape`/`Proxy` target for a route key.
#[derive(Debug, Clone)]
pub struct PolicyBinding {
	/// The ext-host proxy shape (a `|` union for a dynamic selector).
	pub Shape: String,

	/// The ext-host proxy method (a `|` union for a dynamic selector).
	pub Proxy: String,

	/// Why the target is authored instead of derived.
	pub Reason: String,
}

/// Validates one PolicyBinding row: Reason is required.
pub fn Validate_PolicyBinding(Body: &PolicyBinding) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveReversePolicyBinding: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveReversePolicyBinding Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	PolicyBindingKind,
	"DeriveReversePolicyBinding",
	PolicyBinding,
	Columns = ["Shape", "Proxy", "Reason"],
	Validate = Validate_PolicyBinding
);

/// Canonical Container row for one PolicyBinding.
pub type PolicyBindingContainer = Carrier::Row<PolicyBindingKind>;

impl PolicyBinding {
	/// Wraps this PolicyBinding row as one canonical Container row.
	pub fn As_Container(&self) -> PolicyBindingContainer {
		PolicyBindingContainer::From_Body(
			format!("DeriveReversePolicyBinding:{}", self.Reason),
			self.clone(),
		)
	}
}
