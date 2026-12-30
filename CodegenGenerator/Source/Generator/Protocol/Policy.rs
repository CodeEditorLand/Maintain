//! # Codegen::Generator::Protocol::Policy: the typed protocol policy
//!
//! ## Contract
//!
//! - `DefaultProvider`: provider for a handler row without an authored override
//!   (`Native`, `Relay`, `Discard` or `Passthrough`).
//! - `DefaultMatch`: match kind for every handler row.
//! - `DefaultState`: state for every handler row.
//! - `TilePrefix`: tile-id prefix; a row's tile id is `<TilePrefix>/<Surface>`.
//! - `ProviderOverrides`: authored per-surface provider overrides; each surface
//!   must be a derived `ExtHostRPC/<Shape>` handler surface and each provider a
//!   valid provider value.
//! - `ExcludedShapes`: upstream shapes excluded from the `ExtHostRPC` row set;
//!   each shape must be declared by the upstream protocol fact.
//! - `Authored`: the single typed policy value `Maintain.Codegen.Protocol`
//!   reads; it is hashed into the derived-row source digest.
//! - `Path`: the authored policy path named by provenance and registry rows.
//!
//! ## Limits
//!
//! - Policy only; row derivation and validation live in
//!   `Codegen::Generator::Protocol::Rows`.

/// One authored per-surface provider override.
pub struct ProviderOverride {
	/// Exact `ExtHostRPC/<Shape>` surface.
	pub Surface:&'static str,

	/// Provider value (`Native`, `Relay`, `Discard` or `Passthrough`).
	pub Provider:&'static str,
}

/// The typed protocol policy value.
pub struct Type {
	/// Provider for a handler row without an authored override.
	pub DefaultProvider:&'static str,

	/// Match kind for every handler row.
	pub DefaultMatch:&'static str,

	/// State for every handler row.
	pub DefaultState:&'static str,

	/// Tile-id prefix (`<TilePrefix>/<Surface>`).
	pub TilePrefix:&'static str,

	/// Authored per-surface provider overrides.
	pub ProviderOverrides:&'static [ProviderOverride],

	/// Upstream shapes excluded from the `ExtHostRPC` row set.
	pub ExcludedShapes:&'static [&'static str],
}

/// The authored protocol policy path.
pub const Path:&str =
	"Element/Maintain/CodegenGenerator/Source/Generator/Protocol/Policy.rs";

/// The one typed protocol policy `Maintain.Codegen.Protocol` reads.
pub const Authored:Type = Type {
	DefaultProvider:"Passthrough",

	DefaultMatch:"exact",

	DefaultState:"ProductTile",

	TilePrefix:"Mountain",

	ProviderOverrides:&[],

	ExcludedShapes:&[],
};
