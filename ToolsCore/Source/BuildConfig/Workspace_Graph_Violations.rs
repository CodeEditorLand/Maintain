//! # ToolsCore::BuildConfig::Workspace_Graph_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Workspace_Graph_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Workspace graph completeness: discovered crate manifests match
/// `[workspace] members`, member `workspace = true` keys resolve in
/// `[workspace.dependencies]`, and internal workspace dependency entries point
/// at current members and are referenced by at least one member.
pub(super) fn Fn(Root: &Path, Members: &[String]) -> Vec<String> {
	let Root_Text = Hosted::Scan::File::Text(&Root.join("Cargo.toml"))
		.ok()
		.map(|Text| Text.to_string())
		.unwrap_or_default();

	let Root_Manifest: Option<toml::Value> = toml::from_str(&Root_Text).ok();

	let mut Out: Vec<String> = Vec::new();

	if let Some(Manifest) = &Root_Manifest {
		for Each in Discovered_Crate_Directories(Root, Manifest) {
			if !Members.iter().any(|Member| *Member == Each) {
				Out.push(format!(
					"orphan crate manifest `{Each}/Cargo.toml` is not listed in [workspace] members"
				));
			}
		}
	}

	for Member in Members {
		if !Root.join(Member).join("Cargo.toml").is_file() {
			Out.push(format!("workspace member `{Member}` has no Cargo.toml"));
		}
	}

	let Dependencies = Root_Manifest
		.as_ref()
		.and_then(|Each| Each.get("workspace"))
		.and_then(|Each| Each.get("dependencies"))
		.and_then(|Each| Each.as_table());

	let mut Keys: Vec<String> = Root_Manifest
		.as_ref()
		.and_then(|Each| Hosted::Workspace::Parse(Each).ok())
		.map(|Each| Each.Dependencies)
		.unwrap_or_default();

	Keys.sort();

	let mut Referenced: Vec<String> = Vec::new();

	for Member in Members {
		let Some(Manifest) = Member_Manifest(Root, Member) else {
			continue;
		};

		for Key in Workspace_References(&Manifest) {
			if !Keys.contains(&Key) {
				Out.push(format!(
					"{Member}: dependency `{Key}` uses workspace = true but [workspace.dependencies] has no `{Key}`"
				));
			}

			Referenced.push(Key);
		}
	}

	Referenced.sort();

	Referenced.dedup();

	if let Some(Table) = Dependencies {
		let mut Internal: Vec<String> = Vec::new();

		for (Key, Value) in Table {
			let Some(Path) = Value.get("path").and_then(|Each| Each.as_str())
			else {
				continue;
			};

			let Path_Text = Hosted::Path::Slash::Fn(Path);

			if !(Path_Text.starts_with("Element/")
				|| Path_Text.starts_with("Substrate/"))
			{
				continue;
			}

			Internal.push(Key.clone());

			if !Members.iter().any(|Member| *Member == Path_Text) {
				Out.push(format!(
					"[workspace.dependencies] `{Key}` points at `{Path_Text}`, which is not a workspace member"
				));
			}
		}

		for Key in Internal {
			if !Referenced.contains(&Key) {
				Out.push(format!(
					"internal [workspace.dependencies] `{Key}` is not referenced by any member"
				));
			}
		}
	}

	Out.sort();

	Out.dedup();

	Out
}


use super::Member_Manifest::Fn as Member_Manifest;
use super::Workspace_References::Fn as Workspace_References;
use super::Discovered_Crate_Directories::Fn as Discovered_Crate_Directories;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
