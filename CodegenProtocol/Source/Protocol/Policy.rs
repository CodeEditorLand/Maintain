//! # CodegenProtocol::Protocol::Policy: the typed protocol policy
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
//!   `CodegenProtocol::Protocol::Rows`.

/// One authored per-surface provider override.
#[derive(Clone)]
pub struct ProviderOverride {
	/// Exact `ExtHostRPC/<Shape>` surface.
	pub Surface: &'static str,

	/// Provider value (`Native`, `Relay`, `Discard` or `Passthrough`).
	pub Provider: &'static str,
}

/// The typed protocol policy value.
#[derive(Clone)]
pub struct ProtocolPolicy {
	/// Provider for a handler row without an authored override.
	pub DefaultProvider: &'static str,

	/// Match kind for every handler row.
	pub DefaultMatch: &'static str,

	/// State for every handler row.
	pub DefaultState: &'static str,

	/// Tile-id prefix (`<TilePrefix>/<Surface>`).
	pub TilePrefix: &'static str,

	/// Authored per-surface provider overrides.
	pub ProviderOverrides: &'static [ProviderOverride],

	/// Upstream shapes excluded from the `ExtHostRPC` row set.
	pub ExcludedShapes: &'static [&'static str],
}

/// The authored protocol policy path.
pub const Path: &str =
	"Element/Maintain/CodegenProtocol/Source/Protocol/Policy.rs";

/// The one typed protocol policy `Maintain.Codegen.Protocol` reads.
pub const Authored: ProtocolPolicy = ProtocolPolicy {
	DefaultProvider: "Passthrough",

	DefaultMatch: "exact",

	DefaultState: "ProductTile",

	TilePrefix: "Mountain",

	ProviderOverrides: &[],

	ExcludedShapes: &[],
};

/// Validates one ProviderOverride row: Surface is required.
pub fn Validate_ProviderOverride(
	Body: &ProviderOverride,
) -> Result<(), String> {
	if Body.Surface.trim().is_empty() {
		return Err(String::from(
			"CodegenProtocolProviderOverride: Surface is required",
		));
	}

	Ok(())
}

// Canonical CodegenProtocolProviderOverride Container kind (`Body =
// ProviderOverride`).
Carrier::Define_Container_Kind!(
	ProviderOverrideKind,
	"CodegenProtocolProviderOverride",
	ProviderOverride,
	Columns = ["Surface", "Provider"],
	Validate = Validate_ProviderOverride
);

/// Canonical Container row for one ProviderOverride.
pub type ProviderOverrideContainer = Carrier::Row<ProviderOverrideKind>;

impl ProviderOverride {
	/// Wraps this ProviderOverride row as one canonical Container row.
	pub fn As_Container(&self) -> ProviderOverrideContainer {
		ProviderOverrideContainer::From_Body(
			format!("CodegenProtocolProviderOverride:{}", self.Surface),
			self.clone(),
		)
	}
}

/// Validates one Type row: DefaultProvider is required.
pub fn Validate_Type(Body: &ProtocolPolicy) -> Result<(), String> {
	if Body.DefaultProvider.trim().is_empty() {
		return Err(String::from(
			"CodegenProtocolType: DefaultProvider is required",
		));
	}

	Ok(())
}

// Canonical CodegenProtocolType Container kind (`Body = Type`).
Carrier::Define_Container_Kind!(
	TypeKind,
	"CodegenProtocolType",
	ProtocolPolicy,
	Columns = [
		"DefaultProvider",
		"DefaultMatch",
		"DefaultState",
		"TilePrefix",
		"ProviderOverrides",
		"ExcludedShapes"
	],
	Validate = Validate_Type
);

/// Canonical Container row for one Type.
pub type TypeContainer = Carrier::Row<TypeKind>;

impl ProtocolPolicy {
	/// Wraps this Type row as one canonical Container row.
	pub fn As_Container(&self) -> TypeContainer {
		TypeContainer::From_Body(
			format!("CodegenProtocolType:{}", self.DefaultProvider),
			self.clone(),
		)
	}
}
