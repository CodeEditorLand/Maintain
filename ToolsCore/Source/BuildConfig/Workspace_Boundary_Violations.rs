//! # ToolsCore::BuildConfig::Workspace_Boundary_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Workspace_Boundary_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Workspace boundary violations: member profile/workspace tables, Substrate
/// to Element dependency inversion, dependencies on the top-level Maintain
/// consumer, and normal/build dependency cycles.
pub(super) fn Fn(
	Root: &Path,

	Members: &[String],
) -> Vec<String> {
	let mut Names: Vec<(String, String)> = Vec::new();

	for Member in Members {
		if let Some(Manifest) = Member_Manifest(Root, Member) {
			if let Some(Name) = Package_Name(&Manifest) {
				Names.push((Name, Member.clone()));
			}
		}
	}

	let Directory = |Package: &str| -> Option<String> {
		Names
			.iter()
			.find(|(Name, _)| Name.as_str() == Package)
			.map(|(_, Member)| Member.clone())
	};

	let mut Out: Vec<String> = Vec::new();

	let mut Edges: Vec<(String, Vec<String>)> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		if Manifest.get("profile").is_some() {
			Out.push(format!(
				"{Member}: member manifest declares a [profile] table; profiles live only in the workspace manifest"
			));
		}

		if Manifest.get("workspace").is_some() {
			Out.push(format!("{Member}: nested [workspace] table is refused"));
		}

		let Some(Name) = Package_Name(&Manifest) else {
			continue;
		};

		let All = Dependency_Packages(&Manifest, true);

		for Dependency in &All {
			if let Some(Target) = Directory(Dependency) {
				if Member.starts_with("Substrate/")
					&& Target.starts_with("Element/")
				{
					Out.push(format!(
						"{Name} ({Member}): Substrate crate must not depend on Element crate {Dependency}"
					));
				}
			}

			if Dependency == "Maintain" && Name != "Maintain" {
				Out.push(format!(
					"{Name} ({Member}): must not depend on the top-level Maintain consumer"
				));
			}
		}

		Edges.push((Name, Dependency_Packages(&Manifest, false)));
	}

	fn Visit(
		Node: &str,

		Edges: &[(String, Vec<String>)],

		Color: &mut BBTreeMap<String, u8>,

		Stack: &mut Vec<String>,

		Out: &mut Vec<String>,
	) {
		Color.insert(Node.to_string(), 1);

		Stack.push(Node.to_string());

		if let Some((_, Deps)) =
			Edges.iter().find(|(Name, _)| Name.as_str() == Node)
		{
			for Dependency in Deps {
				if !Edges
					.iter()
					.any(|(Name, _)| Name.as_str() == Dependency.as_str())
				{
					continue;
				}

				match Color.get(Dependency).copied().unwrap_or(0) {
					0 => Visit(Dependency, Edges, Color, Stack, Out),

					1 => {
						let Start = Stack
							.iter()
							.position(|Each| Each == Dependency)
							.unwrap_or(0);

						let mut Path = Stack[Start..].to_vec();

						Path.push(Dependency.clone());

						Out.push(format!(
							"dependency cycle: {}",
							Path.join(" -> ")
						));
					},

					_ => {},
				}
			}
		}

		Stack.pop();

		Color.insert(Node.to_string(), 2);
	}

	let Names_List: Vec<String> =
		Edges.iter().map(|(Name, _)| Name.clone()).collect();

	let mut Color: BBTreeMap<String, u8> = BBTreeMap::new();

	let mut Stack: Vec<String> = Vec::new();

	for Name in Names_List {
		if Color.get(&Name).copied().unwrap_or(0) == 0 {
			Visit(&Name, &Edges, &mut Color, &mut Stack, &mut Out);
		}
	}

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;
use super::Package_Name::Fn as Package_Name;
use super::Dependency_Packages::Fn as Dependency_Packages;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
