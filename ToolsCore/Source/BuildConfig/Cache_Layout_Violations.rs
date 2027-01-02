//! # ToolsCore::BuildConfig::Cache_Layout_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Cache_Layout_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Static guard that every shared cache family resolves through
/// `Hosted::Cache::Layout` and no cache owner repeats a family root/policy
/// literal. Documented exceptions: `Hosted::Derivation::Incremental` uses the
/// OS temp root and the Registry Reactor keeps its legacy
/// `LAND_REACTOR_REGISTRY_*` knob adapter.
pub(super) fn Fn(Root: &Path) -> Vec<String> {
	const LAYOUT: &str = "Substrate/Hosted/Source/Cache/Layout.rs";

	const LAYOUT_MARKERS: &[&str] = &[
		"pub enum Kind",
		"Kind::Stage",
		"Kind::Emit",
		"Kind::Fact",
		"Kind::Rest_Build",
		"Kind::Rest_Test_Compile",
		"Kind::Frontend",
		"Kind::Bundle",
		"Kind::Registry",
		"Kind::Scan",
		"Kind::Mountain_Script",
		"pub fn Limits(",
		"pub fn Knob(",
		"pub fn Directory(",
		"pub fn Resolve(",
		"pub fn All(",
		"\"stage-cache\"",
		"\"emit-cache\"",
		"\"fact-cache\"",
		"\"rest-build-cache\"",
		"\"rest-test-compile\"",
		"\"frontend-cache\"",
		"\"bundle-cache\"",
		"\"registry-cache\"",
		"\"scan-cache\"",
		"\"land-build-reactor\"",
		"LAND_STAGE_CACHE",
		"LAND_REACTOR_EMIT_CACHE",
		"LAND_REACTOR_REST_CACHE",
		"LAND_REACTOR_FRONTEND_CACHE",
		"LAND_REACTOR_BUNDLE_CACHE",
		"LAND_SCAN_CACHE",
		"LAND_MOUNTAIN_SCRIPT_CACHE",
	];

	const OWNERS: &[(&str, &[&str])] = &[
		(
			"Substrate/Hosted/Source/Stage/Cache.rs",
			&["Layout::Resolve", "Layout::Kind::Stage", "Layout::Limits"],
		),
		(
			"Substrate/Eliminate/Source/Stage/Emit/Cache.rs",
			&["Layout::Resolve", "Layout::Kind::Emit", "Layout::Limits"],
		),
		(
			"Element/Rest/Configuration/Build/Cache.rs",
			&["Layout::Resolve", "Layout::Kind::Rest_Build", "Layout::Limits"],
		),
		(
			"Element/Rest/Configuration/Source/Test/Build/Cache.rs",
			&[
				"Layout::Directory",
				"Layout::Kind::Rest_Test_Compile",
				"Layout::Limits",
			],
		),
		(
			"Element/Rest/Configuration/Source/Bundler/Cache.rs",
			&["Layout::Limits", "Layout::Kind::Rest_Build"],
		),
		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Run.rs",
			&["Layout::Resolve", "Layout::Kind::Frontend", "Layout::Knob"],
		),
		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Run.rs",
			&["Layout::Resolve", "Layout::Kind::Bundle", "Layout::Knob"],
		),
		(
			"Element/Mountain/Composition/Configuration/Source/Registry/SettleRegistries/Reactor.rs",
			&["Layout::Resolve", "Layout::Kind::Registry", "Limits_From_Env"],
		),
		(
			"Element/Rest/Configuration/Source/Fact/Scan/Cache/Config/From_Env.rs",
			&["Layout::Directory", "Layout::Kind::Fact"],
		),
		(
			"Substrate/Hosted/Source/Scan/Cache.rs",
			&["Layout::Resolve", "Layout::Kind::Scan", "Layout::Limits"],
		),
		(
			"Element/Mountain/Configuration/Build/Reactor/Manifest.rs",
			&[
				"Layout::Directory",
				"Layout::Kind::Mountain_Script",
				"Layout::Limits",
			],
		),
		(
			"Element/Maintain/Configuration/Source/Documentation/Render/Crate.rs",
			&["Layout::Limits", "Layout::Kind::Stage"],
		),
	];

	let mut Out: Vec<String> = Vec::new();

	let Layout_Text = Hosted::Scan::File::Text(&Root.join(LAYOUT))
		.ok()
		.map(|Text| Text.to_string())
		.unwrap_or_default();

	for &Marker in LAYOUT_MARKERS {
		if !Layout_Text.contains(Marker) {
			Out.push(format!(
				"{LAYOUT}: missing cache layout marker `{Marker}`"
			));
		}
	}

	for &(Relative, Markers) in OWNERS {
		let Ok(Text) = Hosted::Scan::File::Text(&Root.join(Relative)) else {
			Out.push(format!("{Relative}: missing cache owner source"));

			continue;
		};

		let Code = Code_Text(&Text);

		for &Marker in Markers {
			if !Code.contains(Marker) {
				Out.push(format!(
					"{Relative}: cache owner does not resolve through Layout (`{Marker}` missing)"
				));
			}
		}

		Out.extend(Cache_Layout_Source_Violations(Relative, &Text));
	}

	let Derivation = Hosted::Scan::File::Text(
		&Root.join("Substrate/Hosted/Source/Derivation/Incremental.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	if !Derivation.contains("land-deriver-cache-v1")
		|| !Derivation.contains("LAND_DERIVER_CACHE_DIR")
	{
		Out.push(String::from(
			"Substrate/Hosted/Source/Derivation/Incremental.rs: documented OS-temp cache-root exception drifted"
		));
	}

	Out
}


use super::Code_Text::Fn as Code_Text;
use super::Cache_Layout_Source_Violations::Fn as Cache_Layout_Source_Violations;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
