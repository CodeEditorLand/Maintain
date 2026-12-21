//! # Configuration::Load: read `land-config.json`
//!
//! ## Contract
//!
//! - `Fn(ConfigPath) -> Result<Configuration::Struct, String>`: reads the file
//!   at `ConfigPath` and parses it as JSON5.
//! - `Workspace::Fn(WorkspaceRoot) -> Result<Configuration::Struct, String>`:
//!   joins `.vscode/land-config.json` onto `WorkspaceRoot` and delegates to
//!   `Fn`.
//! - `MUST` accept comments in the file (mechanism: `json5::from_str`).
//! - Refuses a missing file, a read failure and a parse failure with
//!   `Err(String)` (mechanism: `Result` and the `M` context macro).
//!
//! ## Limits
//!
//! - Does not supply defaults for absent keys: a missing file is an error, not
//!   an empty configuration.
//! - Does not search for the file: the caller names the path or the root.
//!
//! Cohesive mechanism: `Workspace::Fn` joins the one relative path and
//! delegates to `Fn`; both are the one reader.
//! Test harness: the inline `Tests` module holds the discovery identity
//! `test_load_config` and is not renamed.

use std::path::Path;

pub mod Workspace {
	//! # Configuration::Load::Workspace: load from a workspace root
	//!
	//! ## Contract
	//!
	//! - `Fn(WorkspaceRoot) -> Result<Configuration::Struct, String>`: joins
	//!   `.vscode/land-config.json` onto `WorkspaceRoot` and delegates to the
	//!   parent `Fn`.
	//!
	//! ## Limits
	//!
	//! - Does not search upward for a workspace root: the root is named.
	//! - Does not supply a default: a missing file is an error.

	/// Load the configuration file below `WorkspaceRoot`.
	///
	/// # Errors
	///
	/// Returns `Err` when the joined file is missing, unreadable or not valid
	/// JSON5, as reported by `Fn`.
	pub fn Fn(
		WorkspaceRoot:&str,
	) -> Result<crate::Configuration::Struct, String> {
		let ConfigPath = std::path::Path::new(WorkspaceRoot)
			.join(".vscode")
			.join("land-config.json");

		crate::Configuration::Load::Fn(&ConfigPath)
	}
}

/// Load the configuration file at `ConfigPath`.
///
/// # Errors
///
/// Returns `Err` when `ConfigPath` does not exist, cannot be read, or its
/// contents are not valid JSON5.
pub fn Fn(ConfigPath:&Path) -> Result<crate::Configuration::Struct, String> {
	match ConfigPath.exists() {
		true => {},

		false => {
			return Err(format!(
				"Configuration file not found: {}",
				ConfigPath.display()
			));
		},
	}

	let Content = M!(std::fs::read_to_string(ConfigPath) |> Context("Failed to read config file"))?;

	Ok({
		let Eliminated:crate::Configuration::Struct = M!(json5::from_str(&Content) |> Context("Failed to parse config JSON"))?;

		Eliminated
	})
}

/// Empty placeholder; asserts nothing.
#[cfg(test)]
mod Tests {
	use super::*;

	/// Placeholder case: has no assertion.
	#[test]
	fn test_load_config() {}
}
