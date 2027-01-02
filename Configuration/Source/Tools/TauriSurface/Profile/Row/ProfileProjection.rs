//! # Tools::TauriSurface::Profile::Row::ProfileProjection: one resolved Land profile's exact Tauri security projection.
//!
//! ## Contract
//!
//! - `Struct`: One resolved Land profile's exact Tauri security projection.
//! - `Fn`: validates one row body (wired through
//!   `Common::Define_Notice_Kind!`).
//! - `Type`: the canonical `ProfileProjectionKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One resolved Land profile's exact Tauri security projection.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Struct {
	/// Land profile name (for example `production` or `debug-reactor`).
	pub Profile: String,

	/// Cargo profile the route builds with (`dev` or `release`).
	pub CargoProfile: String,

	/// Resolved Mountain Cargo features (route features plus tier-derived
	/// features), sorted and deduplicated.
	pub Features: Vec<String>,

	/// Capability identifier of the profile-exact capability document.
	pub CapabilityIdentifier: String,

	/// App permission identifier of the profile-exact command aggregate.
	pub PermissionIdentifier: String,

	/// Sorted unique webview/plugin permissions plus the profile-scoped app
	/// permission aggregate.
	pub Permissions: Vec<String>,

	/// Sorted unique application command wire names this profile may invoke.
	pub AllowedCommands: Vec<String>,

	/// CSP directive/value pairs for the profile's Tauri config.
	pub Csp: Vec<(String, String)>,

	/// Rendered capability document for the opt-in build override; it stays
	/// in memory and is never written to a file.
	pub CapabilityJSON: String,

	/// Rendered app permission TOML (`permissions/profiles/<profile>.toml`).
	pub PermissionTOML: String,
}

/// Validates one ProfileProjection row: Profile is required.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Profile.trim().is_empty() {
		return Err(String::from(
			"ConfigurationProfileProjection: Profile is required",
		));
	}

	Ok(())
}

// Canonical ConfigurationProfileProjection Container kind (`Body =
// ProfileProjection`).
Common::Define_Notice_Kind!(
	ProfileProjectionKind,
	"ConfigurationProfileProjection",
	Struct,
	Columns = [
		"Profile",
		"CargoProfile",
		"Features",
		"CapabilityIdentifier",
		"PermissionIdentifier",
		"Permissions",
		"AllowedCommands",
		"Csp",
		"CapabilityJSON",
		"PermissionTOML"
	],
	Validate = Fn
);

/// Canonical Container row for one ProfileProjection.
pub type Type = Common::Notice::Row<ProfileProjectionKind>;

impl Struct {
	/// Wraps this ProfileProjection row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			format!("ConfigurationProfileProjection:{}", self.Profile),
			self.clone(),
		)
	}
}
