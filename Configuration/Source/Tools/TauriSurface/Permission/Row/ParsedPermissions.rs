//! # Tools::TauriSurface::Permission::Row::ParsedPermissions: the parsed aggregate permission file.
//!
//! ## Contract
//!
//! - `Struct`: The parsed aggregate permission file.
//! - `Type`: the canonical `ParsedPermissionsKind` Container row;
//!   `As_Container` wraps the body.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// The parsed aggregate permission file.
#[derive(
	Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Struct {
	/// Every `commands.allow` wire name.
	pub Allow: Vec<String>,

	/// Every declared permission identifier.
	pub Identifiers: Vec<String>,

	/// The `[default]` aggregate's `permissions` entries.
	pub AggregatePermissions: Vec<String>,
}

// Canonical ConfigurationParsedPermissions Container kind (`Body =
// ParsedPermissions`).
Common::Define_Notice_Kind!(
	ParsedPermissionsKind,
	"ConfigurationParsedPermissions",
	Struct,
	Columns = ["Allow", "Identifiers", "AggregatePermissions"]
);

/// Canonical Container row for one ParsedPermissions.
pub type Type = Common::Notice::Row<ParsedPermissionsKind>;

impl Struct {
	/// Wraps this ParsedPermissions row as one canonical Container row.
	pub fn As_Container(&self) -> Type {
		Type::From_Body(
			String::from("ConfigurationParsedPermissions"),
			self.clone(),
		)
	}
}
