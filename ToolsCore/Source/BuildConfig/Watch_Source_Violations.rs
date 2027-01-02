//! # ToolsCore::BuildConfig::Watch_Source_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Watch_Source_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Violations in one build-script or emitter source.
pub(super) fn Fn(Relative: &str, Text: &str, Out: &mut Vec<String>) {
	if Text.contains(".git/index") {
		Out.push(format!("{Relative}: watches .git/index"));
	}

	if Text.contains("Directives.Watch(")
		|| Text.contains("Directives.Watch_Exact(")
	{
		Out.push(format!(
			"{Relative}: uses plain Watch/Watch_Exact instead of Watch_Existing"
		));
	}

	if Text.contains("println!(\"cargo:rerun-if-changed=")
		&& !Text.contains(".exists()")
		&& !Relative.ends_with("Build/Discover.rs")
	{
		Out.push(format!(
			"{Relative}: prints an unguarded rerun-if-changed directive"
		));
	}

	for Line in Text.lines() {
		let Some(At) = Line.find("Watch_Existing(") else {
			continue;
		};

		let Rest = Line[At + "Watch_Existing(".len()..].trim_start();

		let Some(Literal) = Rest.strip_prefix('"') else {
			continue;
		};

		let Some(End) = Literal.find('"') else {
			continue;
		};

		let Path = &Literal[..End];

		let First = Path.split(['/', '\\']).next().unwrap_or("");

		// A relative-up or absolute path names an external input (the shared
		// store, a sibling crate); only a package-root component is over-broad.
		if First == ".." || First.is_empty() {
			continue;
		}

		if EXCLUDED_WATCH_COMPONENTS.contains(&First) {
			Out.push(format!(
				"{Relative}: Watch_Existing names over-broad `{First}` in `{Path}`"
			));
		}
	}
}


use super::Excluded_Watch_Components::Const as EXCLUDED_WATCH_COMPONENTS;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
