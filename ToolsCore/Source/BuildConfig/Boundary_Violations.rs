//! # ToolsCore::BuildConfig::Boundary_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Boundary_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Direct dependency boundary violations between the command-binary crates.
pub(super) fn Fn(Root: &Path, Members: &[String]) -> Vec<String> {
	const RULES: &[(&str, &[&str])] = &[
		(
			"Store",
			&[
				"Rest", "Maintain", "Exchange", "Mountain", "Grove", "Air",
				"Echo", "Mist", "Vine", "Cache",
			],
		),
		(
			"Tabular",
			&[
				"Rest", "Maintain", "Exchange", "Mountain", "Grove", "Air",
				"Echo", "Mist", "Vine", "Cache",
			],
		),
		(
			"Exchange",
			&[
				"Rest", "Maintain", "Mountain", "Grove", "Air", "Echo", "Mist",
				"Vine", "Cache",
			],
		),
		(
			"Rest",
			&[
				"Maintain", "Exchange", "Mountain", "Grove", "Air", "Echo",
				"Mist", "Vine", "Cache",
			],
		),
	];

	let mut Out: Vec<String> = Vec::new();

	let mut Maintain_Rest = false;

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		let Some(Name) = Package_Name(&Manifest) else {
			continue;
		};

		for (Key, Value) in Dependencies(&Manifest) {
			let Package = Dependency_Package(&Key, &Value);

			if Name == "Maintain" && Package == "Rest" {
				Maintain_Rest = true;
			}

			if let Some((_, Forbidden)) =
				RULES.iter().find(|(Each, _)| *Each == Name.as_str())
			{
				if Forbidden.iter().any(|Each| *Each == Package) {
					Out.push(format!("{Name} must not depend on {Package}"));
				}
			}
		}
	}

	if !Maintain_Rest {
		Out.push(String::from(
			"Maintain must keep its Rest dependency (the documented rebuild edge)",
		));
	}

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;
use super::Package_Name::Fn as Package_Name;
use super::Dependencies::Fn as Dependencies;
use super::Dependency_Package::Fn as Dependency_Package;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
