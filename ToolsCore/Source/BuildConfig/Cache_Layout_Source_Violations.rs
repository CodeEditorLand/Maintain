//! # ToolsCore::BuildConfig::Cache_Layout_Source_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Cache_Layout_Source_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Duplicate cache layout literals or owner calls in one cache owner source.
pub(super) fn Fn(Relative: &str, Text: &str) -> Vec<String> {
	let Code = Code_Text(Text);

	let mut Out: Vec<String> = Vec::new();

	for Prefix in [
		"LAND_STAGE_CACHE",
		"LAND_REACTOR_EMIT_CACHE",
		"LAND_REACTOR_REST_CACHE",
		"LAND_REACTOR_FRONTEND_CACHE",
		"LAND_REACTOR_BUNDLE_CACHE",
		"LAND_SCAN_CACHE",
		"LAND_MOUNTAIN_SCRIPT_CACHE",
	] {
		let Token = format!("\"{Prefix}");

		if Code.contains(&Token) {
			Out.push(format!(
				"{Relative}: duplicated cache family prefix `{Prefix}` (use Hosted::Cache::Layout::Limits/Knob)"
			));
		}
	}

	for Directory in [
		"stage-cache",
		"emit-cache",
		"fact-cache",
		"rest-build-cache",
		"rest-test-compile",
		"frontend-cache",
		"bundle-cache",
		"registry-cache",
		"scan-cache",
		"land-build-reactor",
	] {
		let Token = format!("\"{Directory}\"");

		if Code.contains(&Token) {
			Out.push(format!(
				"{Relative}: duplicated cache directory literal `{Directory}` (use Hosted::Cache::Layout::Directory/Resolve)"
			));
		}
	}

	if Code.contains("Limits::From_Env(") {
		Out.push(format!(
			"{Relative}: direct Limits::From_Env call (use Hosted::Cache::Layout::Limits)"
		));
	}

	if Code.contains("Shared::Root(") {
		Out.push(format!(
			"{Relative}: direct Shared::Root call (use Hosted::Cache::Layout::Resolve)"
		));
	}

	Out
}


use super::Code_Text::Fn as Code_Text;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
