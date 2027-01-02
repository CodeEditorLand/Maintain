//! # ToolsCore::BuildConfig::Element_Configs: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Element_Configs` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Workspace member directories that still carry their own
/// `.cargo/config.toml`.
pub(super) fn Fn(Root: &Path, Members: &[String]) -> Vec<String> {
	let mut Out = Vec::new();

	for Member in Members {
		if Root.join(Member).join(".cargo/config.toml").is_file() {
			Out.push(format!("{Member}/.cargo/config.toml"));
		}
	}

	Out
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
