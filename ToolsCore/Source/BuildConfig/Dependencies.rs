//! # ToolsCore::BuildConfig::Dependencies: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Dependencies` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Every dependency entry of one manifest across the normal, build, dev and
/// target-specific tables: `(key, value)`.
pub(super) fn Fn(Manifest: &toml::Value) -> Vec<(String, toml::Value)> {
	let mut Out: Vec<(String, toml::Value)> = Vec::new();

	let mut Collect = |Container: &toml::Value| {
		for Table in ["dependencies", "build-dependencies", "dev-dependencies"]
		{
			if let Some(Entries) =
				Container.get(Table).and_then(|Each| Each.as_table())
			{
				for (Key, Value) in Entries {
					Out.push((Key.clone(), Value.clone()));
				}
			}
		}
	};

	Collect(Manifest);

	if let Some(Targets) =
		Manifest.get("target").and_then(|Each| Each.as_table())
	{
		for Target in Targets.values() {
			Collect(Target);
		}
	}

	Out
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
