//! # Tools::TauriSurface::Permission::Parse::PermissionEntry: collect one `[[permission]]` / `[permission]` entry into `Parsed`.
//!
//! ## Contract
//!
//! - `Fn`: Collect one `[[permission]]` / `[permission]` entry into `Parsed`.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Collect one `[[permission]]` / `[permission]` entry into `Parsed`.
pub(in crate::Tools::TauriSurface) fn Fn(
	Entry: &toml::Value,
	Parsed: &mut ParsedPermissions,
) {
	if let Some(Identifier) =
		Entry.get("identifier").and_then(|Each| Each.as_str())
	{
		Parsed.Identifiers.push(Identifier.to_string());
	}

	if let Some(Allow) = Entry
		.get("commands")
		.and_then(|Each| Each.get("allow"))
		.and_then(|Each| Each.as_array())
	{
		for Item in Allow {
			if let Some(Text) = Item.as_str() {
				Parsed.Allow.push(Text.to_string());
			}
		}
	}
}

use crate::Tools::TauriSurface::Permission::Row::ParsedPermissions::Struct as ParsedPermissions;
