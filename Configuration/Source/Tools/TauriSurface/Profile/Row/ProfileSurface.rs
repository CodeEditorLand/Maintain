//! # Tools::TauriSurface::Profile::Row::ProfileSurface: one deduplicated profile security surface: the parts of a projection that are shared by every profile with identical grants.
//!
//! ## Contract
//!
//! - `Struct`: One deduplicated profile security surface: the parts of a
//!   projection that are shared by every profile with identical grants.
//! - `Type`: the canonical `ProfileSurfaceKind` Container row; `As_Container`
//!   wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// One deduplicated profile security surface: the parts of a projection that
/// are shared by every profile with identical grants.
///
/// `Permissions` holds only the shared permission identifiers (required
/// webview/plugin permissions and non-`default` `appPermissions`). The
/// profile-scoped command permission (`allow-mountain-commands-<profile>`) is
/// intentionally excluded from the equality key: every profile has a distinct
/// identifier, so including it would prevent any surfaces from collapsing.
/// The effective capability permissions of a profile are `Permissions` plus
/// the profile row's `PermissionIdentifier`.
#[derive(
	Debug,
	Clone,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Struct {
	/// Sorted unique shared permission identifiers; the profile-scoped command
	/// permission is carried by `ProfileSecurity::PermissionIdentifier`.
	pub Permissions: Vec<String>,

	/// Sorted unique allowed application command wire names.
	pub AllowedCommands: Vec<String>,

	/// CSP directive/value pairs.
	pub Csp: Vec<(String, String)>,
}

// Canonical ConfigurationProfileSurface Container kind (`Body =
// ProfileSurface`).
Common::Define_Notice_Kind!(
	ProfileSurfaceKind,
	"ConfigurationProfileSurface",
	Struct,
	Columns = ["Permissions", "AllowedCommands", "Csp"]
);

/// Canonical Container row for one ProfileSurface.
pub type Type = Common::Notice::Row<ProfileSurfaceKind>;

impl Struct {
	/// Wraps this ProfileSurface row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ConfigurationProfileSurface"),
			self.clone(),
		)
	}
}
