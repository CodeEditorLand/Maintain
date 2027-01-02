//! # Derivation::SourceInventory::Query: typed presence and anchor queries for validators and gates
//!
//! ## Contract
//!
//! - `Require_Files(Snapshot, Paths)` verifies every required root-relative
//!   source file is a derived file row and fails closed listing the missing
//!   paths; it is the typed replacement for ad-hoc `include_str!`/source-text
//!   existence checks in gates.
//! - `Require_Anchors(Snapshot, Anchors)` resolves every `<Path>#<Symbol>`
//!   anchor through the derived Snapshot anchor query and fails closed listing
//!   missing or ambiguous anchors; `Anchor_Errors` exposes the typed rows.
//! - `Require_Module_Target(Snapshot, Path, Name)` resolves one out-of-line
//!   module file from derived module rows; `Snapshot(Root)` derives the typed
//!   facts through the incremental kernel.
//! - Pure typed-row queries only: no regex, no source text, no `include_str!`.
//!
//! ## Limits
//!
//! - Query/validation helpers only; scanning, parsing and publication live in
//!   the siblings and Store::Derived.

/// Derive the current typed facts for one root through the incremental kernel.
pub fn Snapshot(Root: &Path) -> Result<Snapshot::Struct, String> {
	super::Cache::Incremental(Root)
}

/// Required root-relative files absent from one derived snapshot.
pub fn Missing_Files(Snapshot: &Snapshot::Struct, Paths: &[&str]) -> Vec<String> {
	Paths
		.iter()
		.filter(|Each| Snapshot.File(Each).is_none())
		.map(|Each| Each.to_string())
		.collect()
}

/// Fail closed unless every required source file is a derived file row.
pub fn Require_Files(
	Snapshot: &Snapshot::Struct,

	Paths: &[&str],
) -> Result<(), String> {
	let Missing = Missing_Files(Snapshot, Paths);

	if Missing.is_empty() {
		return Ok(());
	}

	Err(format!(
		"source-inventory: required source file(s) missing from the derived inventory: {}",
		Missing.join(", ")
	))
}

/// Typed errors for every anchor that does not resolve to exactly one row.
pub fn Anchor_Errors(
	Snapshot: &Snapshot::Struct,

	Anchors: &[&str],
) -> Vec<String> {
	Anchors
		.iter()
		.filter_map(|Each| Snapshot.Resolve_Anchor(Each).err())
		.collect()
}

/// Fail closed unless every `<Path>#<Symbol>` anchor resolves to exactly one row.
pub fn Require_Anchors(
	Snapshot: &Snapshot::Struct,

	Anchors: &[&str],
) -> Result<(), String> {
	let Errors = Anchor_Errors(Snapshot, Anchors);

	if Errors.is_empty() {
		return Ok(());
	}

	Err(format!(
		"source-inventory: anchor validation failed: {}",
		Errors.join("; ")
	))
}

/// Typed errors for every anchor that does not resolve to exactly one test row.
pub fn Test_Anchor_Errors(
	Snapshot: &Snapshot::Struct,

	Anchors: &[&str],
) -> Vec<String> {
	Anchors
		.iter()
		.filter_map(|Each| match Each.split_once('#') {
			Some((Path, Symbol)) => Snapshot.Test_Anchor(Path, Symbol).err(),

			None => Some(format!(
				"anchor `{Each}` must be a `<Path>#<Symbol>` string"
			)),
		})
		.collect()
}

/// Fail closed unless every `<Path>#<Symbol>` anchor resolves to exactly one
/// derived test row.
pub fn Require_Test_Anchors(
	Snapshot: &Snapshot::Struct,

	Anchors: &[&str],
) -> Result<(), String> {
	let Errors = Test_Anchor_Errors(Snapshot, Anchors);

	if Errors.is_empty() {
		return Ok(());
	}

	Err(format!(
		"source-inventory: test anchor validation failed: {}",
		Errors.join("; ")
	))
}

/// Resolve the out-of-line target file of module `Name` declared in `Path`.
pub fn Require_Module_Target(
	Snapshot: &Snapshot::Struct,

	Path: &str,

	Name: &str,
) -> Result<String, String> {
	let Some(Target) = Snapshot.Module_Target(Path, Name) else {
		return Err(format!(
			"source-inventory: module `{Name}` in `{Path}` has no resolved out-of-line target file"
		));
	};

	Ok(Target.to_string())
}

use std::path::Path;

use Common::Ontology::Migration::Inventory::Snapshot;
