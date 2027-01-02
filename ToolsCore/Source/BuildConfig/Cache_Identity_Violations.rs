//! # ToolsCore::BuildConfig::Cache_Identity_Violations: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Cache_Identity_Violations` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Scan the stage/generator/cache key sources for non-semantic identity
/// tokens and require their explicit semantic schema/generator markers.
pub(super) fn Fn(Root: &Path) -> Vec<String> {
	const KEY_SOURCES: &[(&str, &[&str])] = &[
		(
			"Substrate/Hosted/Source/Stage/Cache.rs",
			&["land.stage-cache-producer/1", "land.stage-cache-source/1"],
		),
		(
			"Element/Maintain/Configuration/Source/Regenerate/Checkpoint.rs",
			&["land.regenerate-checkpoint/1"],
		),
		("Element/Maintain/Configuration/Source/Regenerate/Stage.rs", &[]),
		(
			"Element/Maintain/Configuration/Source/Validate/Incremental.rs",
			&["Identity_From_Digests"],
		),
		(
			"Element/Maintain/Configuration/Source/Build/Pipeline/Digest/Stage_Digests.rs",
			&["Stage_Digests"],
		),
		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Bundle/Cache/Fingerprint.rs",
			&["land-bundle-cache-key/1", "GENERATOR"],
		),
		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Fingerprint.rs",
			&[],
		),
		(
			"Element/Maintain/Configuration/Source/Build/Transaction/Frontend/Sky_Digest.rs",
			&[],
		),
		("Element/Maintain/Configuration/Source/Gate/Stage.rs", &[]),
		("Element/Maintain/Configuration/Source/Gate/Incremental.rs", &[]),
		("Element/Rest/Configuration/Source/Fact/Scan/Cache.rs", &[]),
		("Element/Rest/Configuration/Source/Fact/Scan/Cache/Key.rs", &[]),
	];

	let mut Out: Vec<String> = Vec::new();

	for &(Relative, Markers) in KEY_SOURCES {
		let Ok(Text) = Hosted::Scan::File::Text(&Root.join(Relative)) else {
			Out.push(format!("{Relative}: missing cache/generator key source"));

			continue;
		};

		Out.extend(Cache_Source_Violations(Relative, &Text));

		for &Marker in Markers {
			if !Text.contains(Marker) {
				Out.push(format!(
					"{Relative}: missing semantic identity marker `{Marker}`"
				));
			}
		}
	}

	Out
}


use super::Cache_Source_Violations::Fn as Cache_Source_Violations;

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
