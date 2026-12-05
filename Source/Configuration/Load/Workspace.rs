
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
pub fn Fn(WorkspaceRoot:&str) -> Result<crate::Configuration::Struct, String> {
	let ConfigPath = std::path::Path::new(WorkspaceRoot)
		.join(".vscode")
		.join("land-config.json");

	crate::Configuration::Load::Fn(&ConfigPath)
}
