//! # Derivation::SourceInventory::Query: typed presence, freshness and anchor queries for validators and gates
//!
//! ## Contract
//!
//! - `Require_Files(Snapshot, Paths)` verifies every required root-relative
//!   source file is a derived file row and fails closed listing the missing
//!   paths; it is the typed replacement for ad-hoc `include_str!`/source-text
//!   existence checks in gates.
//! - `File_Digest(Snapshot, Path)` exposes the derived SHA-256 digest and byte
//!   length of one file row; `File_Matches_Text(Snapshot, Path, Expected)`
//!   compares that typed row with expected text so exact-freshness checks can
//!   accept a fresh artifact without re-reading source files. Both return
//!   `None` when the path has no derived file row, so callers keep their
//!   existing missing/stale fallback diagnostics.
//! - `Leaves_Under(Snapshot, Prefix, Extensions)` returns the sorted
//!   root-relative file paths of one derived directory prefix filtered by
//!   extension (extension names without a leading dot; empty selects every
//!   extension), the typed leaf-pool query generators and tests read.
//! - `Require_Anchors(Snapshot, Anchors)` resolves every `<Path>#<Symbol>`
//!   anchor through the derived Snapshot anchor query and fails closed listing
//!   missing or ambiguous anchors; `Anchor_Errors` exposes the typed rows.
//! - `Require_Module_Target(Snapshot, Path, Name)` resolves one out-of-line
//!   module file from derived module rows; `Snapshot(Root)` derives the typed
//!   facts through the incremental kernel.
//! - Pure typed-row queries only: no regex, no source reads, no `include_str!`.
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

/// The derived SHA-256 digest and byte length for one root-relative file.
pub fn File_Digest<'a>(
	Snapshot: &'a Snapshot::Struct,
	Path: &str,
) -> Option<(&'a str, u64)> {
	let Row = Snapshot.File(Path)?;

	Some((Row.Digest.as_str(), Row.Bytes))
}

/// Whether one derived file row's digest and byte length match `Expected`.
pub fn File_Matches_Text(
	Snapshot: &Snapshot::Struct,
	Path: &str,
	Expected: &str,
) -> Option<bool> {
	let (Digest, Bytes) = File_Digest(Snapshot, Path)?;

	let Expected_Digest = Hosted::Digest::Bytes::Fn(Expected.as_bytes());

	Some(
		Bytes == Expected.len() as u64
			&& Digest == Expected_Digest.as_str(),
	)
}

/// Root-relative file leaves equal to or under `Prefix` whose extension is in
/// `Extensions`, sorted by path. `Extensions` are extension names without a
/// leading dot; an empty slice selects every extension.
pub fn Leaves_Under(
	Snapshot: &Snapshot::Struct,

	Prefix: &str,

	Extensions: &[&str],
) -> Vec<String> {
	let mut Out: Vec<String> = Snapshot
		.Files_Under(Prefix)
		.into_iter()
		.filter(|Each| {
			Extensions.is_empty()
				|| Each
					.Path
					.rsplit('/')
					.next()
					.and_then(|Name| Name.rsplit_once('.'))
					.map(|(_, Ext)| Extensions.contains(&Ext))
					.unwrap_or(false)
		})
		.map(|Each| Each.Path.clone())
		.collect();

	Out.sort();

	Out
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
