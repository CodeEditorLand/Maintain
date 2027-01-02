//! # FeatureCore::Registry::Manifest::Read: read owning Cargo [features] names
//!
//! ## Contract
//!
//! - `Fn`: read every owning crate's authored `[features]` names (excluding `default`),
//!   keyed by owner; used only to check registry/manifest parity.
//!
//! ## Limits
//!
//! - Read-only; returns a message naming the manifest when it cannot be read or parsed.

/// Read every owning crate's authored `[features]` names (excluding
/// `default`), keyed by owner. Used only to check registry/manifest parity.
///
/// # Errors
///
/// Returns a message naming the manifest when it cannot be read or parsed.
pub fn Fn(
	Root: &Path,
) -> Result<BBTreeMap<String, Vec<String>>, String> {
	let mut Out: BBTreeMap<String, Vec<String>> = BBTreeMap::new();

	for (Owner, Relative) in Owner_Manifests {
		let At = Root.join(Relative);

		Out.insert((*Owner).to_string(), {
			let Eliminated: Vec<String> = {
				let Eliminated: toml::Value =
					toml::from_str(&Hosted::Scan::File::Text(&At).map_err(
						|Cause| format!("{}: {Cause}", At.display()),
					)?)
					.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

				Eliminated
			}
			.get("features")
			.and_then(toml::Value::as_table)
			.ok_or_else(|| {
				format!("{}: missing [features] table", At.display())
			})?
			.keys()
			.filter(|Key| Key.as_str() != "default")
			.cloned()
			.collect();

			Eliminated
		});
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::Owners::Const as Owner_Manifests;
