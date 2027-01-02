//! # Tools::TauriSurface::Permission::Parse::PermissionsTOML: parse the aggregate permission TOML into its identifiers, `commands.allow` entries and `[default]` permissions.
//!
//! ## Contract
//!
//! - `Fn`: Parse the aggregate permission TOML into its identifiers, `commands.allow` entries and `[default]` permissions.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Parse the aggregate permission TOML into its identifiers, `commands.allow`
/// entries and `[default]` permissions.
///
/// # Errors
///
/// Returns the TOML parser message when the text is not valid TOML.
pub fn Fn(Text: &str) -> Result<ParsedPermissions, String> {
	let Value: toml::Value =
		toml::from_str(Text).map_err(|Cause| Cause.to_string())?;

	let mut Parsed = ParsedPermissions::default();

	if let Some(Permission) = Value.get("permission") {
		match Permission {
			toml::Value::Array(Items) => {
				for Item in Items {
					CollectPermissionEntry(Item, &mut Parsed);
				}
			},

			Other => CollectPermissionEntry(Other, &mut Parsed),
		}
	}

	if let Some(Identifier) =
		Value.get("identifier").and_then(|Each| Each.as_str())
	{
		Parsed.Identifiers.push(Identifier.to_string());
	}

	if let Some(Default) = Value.get("default") {
		if let Some(Permissions) =
			Default.get("permissions").and_then(|Each| Each.as_array())
		{
			for Permission in Permissions {
				if let Some(Text) = Permission.as_str() {
					Parsed.AggregatePermissions.push(Text.to_string());
				}
			}
		}
	}

	Ok(Parsed)
}

use crate::Tools::TauriSurface::Permission::Parse::PermissionEntry::Fn as CollectPermissionEntry;
use crate::Tools::TauriSurface::Permission::Row::ParsedPermissions::Struct as ParsedPermissions;
