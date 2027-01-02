//! # ValidateModel::Parse::TypeScript::Tier::Tier_Pick: leaf

/// One `Pick<TierXValue>("X", "Default", ...)` row of `Tier.ts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// Default value.
	pub Default: String,

	/// Capability key passed as the first argument.
	pub Key: String,

	/// Union name without the `Tier` prefix and `Value` suffix.
	pub Type_Name: String,
}
