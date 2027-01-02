//! # ToolsCore::BuildConfig::Dependency_Packages: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Dependency_Packages` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Every dependency package a manifest names, optionally including
/// dev-dependencies, across the normal, build and target-specific tables.
pub(super) fn Fn(
	Manifest: &toml::Value,

	Include_Dev: bool,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Collect = |Container: &toml::Value| {
		let Tables: &[&str] = match Include_Dev {
			true => &["dependencies", "build-dependencies", "dev-dependencies"],

			false => &["dependencies", "build-dependencies"],
		};

		for Table in Tables {
			if let Some(Entries) =
				Container.get(Table).and_then(|Each| Each.as_table())
			{
				for (Key, Value) in Entries {
					Out.push(Dependency_Package(Key, Value).to_string());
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


use super::Dependency_Package::Fn as Dependency_Package;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
