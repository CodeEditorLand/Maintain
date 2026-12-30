//! # CodegenOutput::Output::Tier::Table::Capability: one tier-gated capability row
//!
//! ## Contract
//!
//! - `Struct`: one tier-gated capability: the property name, its allowed values
//!   and the default (which must be one of the values).

/// One tier-gated capability: the property name, its allowed values and the
/// default (which must be one of the values).
pub struct Struct {
	/// The capability name, as it appears in the generated `Tier` object.
	pub Name:&'static str,

	/// The allowed tier values for this capability.
	pub Values:&'static [&'static str],

	/// The value used when neither injected tiers nor the environment name
	/// one.
	pub Default:&'static str,
}
