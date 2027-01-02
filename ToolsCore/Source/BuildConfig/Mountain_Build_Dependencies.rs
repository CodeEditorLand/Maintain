//! # ToolsCore::BuildConfig::Mountain_Build_Dependencies: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Mountain_Build_Dependencies` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// The `[build-dependencies]` keys of Element/Mountain's manifest.
pub(super) fn Fn(Root: &Path) -> Vec<String> {
	let Some(Manifest) = Member_Manifest(Root, "Element/Mountain") else {
		return Vec::new();
	};

	let mut Out: Vec<String> = Manifest
		.get("build-dependencies")
		.and_then(|Each| Each.as_table())
		.map(|Table| Table.keys().cloned().collect())
		.unwrap_or_default();

	Out.sort();

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
