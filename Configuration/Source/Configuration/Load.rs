//! # Configuration::Load: read `land-config.json`
//!
//! ## What this is
//!
//! The one reader of the configuration file: it refuses a missing path, reads
//! the bytes, and parses them as JSON5 so the file may carry comments.
//!
//! ## Why it exists
//!
//! Every build and every development run loads the same file, and a second
//! reader would drift from the first. Keeping the read and the parse here
//! means a parse error is reported once, with the path that caused it.
//!
//! ## What it refuses
//!
//! - A silent default: a missing file is an error, not an empty config.
//! - Strict JSON: comments are part of the shipped format.
//! - A second path: the caller names the file.
//!
//! Implementation detail: the inline test name is the discovery identity of
//! the case and is not renamed.

use std::path::Path;

pub mod Workspace {

	//! # Configuration::Load::Workspace: load from a workspace root
	//!
	//! ## What this is
	//!
	//! Joins `.vscode/land-config.json` onto a workspace root and loads it.
	//!
	//! ## Why it exists
	//!
	//! A caller that has a workspace root should not have to spell the relative
	//! path, because two callers that spell it differently read two different
	//! files.
	//!
	//! ## What it refuses
	//!
	//! - A second relative path: the file name lives here once.
	//! - A search: the root is named, not discovered.
	//! - A silent default: a missing file is an error.

	/// Load the configuration file below `WorkspaceRoot`.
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

	let Content = std::fs::read_to_string(ConfigPath)
		.map_err(|Cause| format!("Failed to read config file: {}", Cause))?;

	let Config:crate::Configuration::Struct = json5::from_str(&Content)
		.map_err(|Cause| format!("Failed to parse config JSON: {}", Cause))?;

	Ok(Config)
}

#[cfg(test)]
mod Tests {

	use super::*;

	#[test]
	fn test_load_config() {}
}
