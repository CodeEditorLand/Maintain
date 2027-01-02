//! # ToolsCore::BuildConfig::Identity_Scoped_Guard: one helper leaf of the build-configuration checker
//!
//! ## Contract
//!
//! - `Fn`: preserves the former `BuildConfig::Identity_Scoped_Guard` definition and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `ToolsCore::BuildConfig` router; behavior and diagnostics are unchanged.

/// Static guard for package-scoped Identity revision and dependency identity.
pub(super) fn Fn(Root: &Path) -> (bool, String) {
	let Digest = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot/Digest.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Snapshot = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Read = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Snapshot/Read.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let Dependency = Hosted::Scan::File::Text(
		&Root.join("Substrate/Identity/Source/Dependency.rs"),
	)
	.ok()
	.map(|Text| Text.to_string())
	.unwrap_or_default();

	let mut Missing: Vec<&str> = Vec::new();

	if !Digest.contains("&Snapshot.Tree") {
		Missing.push("Snapshot::Digest seals Snapshot.Tree only");
	}

	if !Snapshot.contains("pub Tree:Tree::SnapshotTree") {
		Missing.push("Snapshot::Struct Tree field");
	}

	if !Read.contains("Tree:super::Tree::SnapshotTree") {
		Missing.push("Snapshot::Read semantic package tree");
	}

	if !Dependency.contains("land.identity.dependency-closure/1") {
		Missing.push("Dependency package closure schema");
	}

	if !Dependency.contains("Closure_Rows") {
		Missing.push("Dependency closure rows");
	}

	(
		Missing.is_empty(),
		match Missing.is_empty() {
			true => String::new(),

			false => format!("missing: {}", Missing.join(", ")),
		},
	)
}


use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
