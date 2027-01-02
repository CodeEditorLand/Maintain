//! # Tools::TauriSurface::Profile::Row::ProfileManifestRow: one profile row recorded in the surface manifest.
//!
//! ## Contract
//!
//! - `Struct`: One profile row recorded in the surface manifest.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `ProfileManifestRowKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One profile row recorded in the surface manifest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Land profile name.
	pub Name: String,

	/// Profile-exact capability identifier.
	pub CapabilityIdentifier: String,

	/// Profile-exact app permission identifier.
	pub PermissionIdentifier: String,

	/// Index into the deduplicated surface table.
	pub Surface: usize,

	/// Number of allowed commands in the profile surface.
	pub AllowedCommands: usize,

	/// Number of granted permissions in the profile surface.
	pub Permissions: usize,

	/// Number of CSP directives in the profile surface.
	pub CspDirectives: usize,
}

/// Validates one ProfileManifestRow row: Name is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"ConfigurationProfileManifestRow: Name is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationProfileManifestRow Container kind (`Body =
// ProfileManifestRow`).
Common::Define_Notice_Kind!(
	ProfileManifestRowKind,
	"ConfigurationProfileManifestRow",
	Struct,
	Columns = [
		"Name",
		"CapabilityIdentifier",
		"PermissionIdentifier",
		"Surface",
		"AllowedCommands",
		"Permissions",
		"CspDirectives"
	],
	Validate = Fn
);

/// Canonical Container row for one ProfileManifestRow.
pub type Type = Common::Notice::Row<ProfileManifestRowKind>;

impl Struct {
	/// Wraps this ProfileManifestRow row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationProfileManifestRow:{}", self.Name),
			self.clone(),
		)
	}
}
