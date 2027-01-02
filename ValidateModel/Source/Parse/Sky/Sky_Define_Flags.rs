//! # ValidateModel::Parse::Sky::Sky_Define_Flags: leaf

/// Flags read from the `define: { ... }` object of `astro.config.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// `...ResolveDefines(<build environment>)` spread appears, where the
	/// environment is `process.env` or the shared `ReadEnvironment()` owner.
	pub Spreads_Resolve: bool,

	/// `__LAND_ROUTE__: JSON.stringify(BakedRoute)` appears.
	pub Land_Route: bool,

	/// `__LandTier_Shim__: JSON.stringify(BakedTierShim)` appears.
	pub Land_Tier_Shim: bool,

	/// `Object.entries(BakedRoute.Tiers)` appears.
	pub Tier_Entries: bool,

	/// `` `import.meta.env.Tier${Capability}` `` appears.
	pub Tier_Template: bool,
}
