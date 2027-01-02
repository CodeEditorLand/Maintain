//! # ToolsCore::BuildConfig::Discovered_Crate_Directories: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Discovered_Crate_Directories` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Discover every crate manifest directory under `Element/` and `Substrate/`,
/// honouring `[workspace] exclude` and nested workspaces.
pub(super) fn Fn(
	Root: &Path,

	Manifest: &toml::Value,
) -> Vec<String> {
	let Excluded: Vec<String> = Hosted::Workspace::Parse(Manifest)
		.map(|Each| Each.Excluded)
		.unwrap_or_default();

	let mut Out: Vec<String> = Vec::new();

	for Group in ["Substrate", "Element"] {
		Walk_Crate_Directories(
			Root,
			&Root.join(Group),
			&Excluded,
			&mut Out,
			true,
		);
	}

	Out.sort();

	Out.dedup();

	Out
}


use super::Walk_Crate_Directories::Fn as Walk_Crate_Directories;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
