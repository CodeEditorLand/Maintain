//! # ValidateModel::Parse::Sky::Sky_Baked_Flags: leaf

/// Flags read from the whole `astro.config.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// `BakedRoute = ResolveRoute(<build environment>)` appears, where the
	/// environment is `process.env` or the shared `ReadEnvironment()` owner.
	pub Baked_Route: bool,

	/// `BakedRoute.Tiers["Shim"] ?? "None"` appears in the shim initialiser.
	pub Tier_Shim_Fallback: bool,
}
