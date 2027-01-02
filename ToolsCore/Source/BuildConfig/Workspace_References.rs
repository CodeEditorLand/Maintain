//! # ToolsCore::BuildConfig::Workspace_References: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Workspace_References` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Dependency keys a manifest references through `workspace = true`.
pub(super) fn Fn(Manifest: &toml::Value) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Collect = |Container: &toml::Value| {
		for Table in ["dependencies", "build-dependencies", "dev-dependencies"]
		{
			if let Some(Entries) =
				Container.get(Table).and_then(|Each| Each.as_table())
			{
				for (Key, Value) in Entries {
					if Value.get("workspace").and_then(|Each| Each.as_bool())
						== Some(true)
					{
						Out.push(Key.clone());
					}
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

	Out.sort();

	Out.dedup();

	Out
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
