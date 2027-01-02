//! # ToolsCore::BuildConfig::Feature_Split: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Feature_Split` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Members that enable a feature on Store/Tabular, depend on them optionally,
/// or declare optional features on Store/Tabular themselves.
pub(super) fn Fn(Root: &Path, Members: &[String]) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		let Name = Package_Name(&Manifest).unwrap_or_default();

		if Name == "Store" || Name == "Tabular" {
			if let Some(Features) =
				Manifest.get("features").and_then(|Each| Each.as_table())
			{
				for Key in Features.keys() {
					if Key.as_str() != "default" {
						Out.push(format!(
							"{Member} declares optional feature `{Key}`"
						));
					}
				}
			}
		}

		for (Key, Value) in Dependencies(&Manifest) {
			let Package = Dependency_Package(&Key, &Value);

			if Package != "Store" && Package != "Tabular" {
				continue;
			}

			if Value.get("optional").and_then(|Each| Each.as_bool())
				== Some(true)
			{
				Out.push(format!("{Member} depends on {Package} optionally"));
			}

			if let Some(Features) =
				Value.get("features").and_then(|Each| Each.as_array())
			{
				if !Features.is_empty() {
					Out.push(format!("{Member} enables {Package} features"));
				}
			}
		}
	}

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;
use super::Package_Name::Fn as Package_Name;
use super::Dependencies::Fn as Dependencies;
use super::Dependency_Package::Fn as Dependency_Package;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
