//! # Identity::Inventory::Directive: the inventory, said the way Cargo reads it
//!
//! ## What this is
//!
//! One function from an inventory to the `cargo:` lines that make a build
//! script rerun when any of it moves.
//!
//! ## Why it exists
//!
//! This is the only place the mapping exists. A watched path and a hashed path
//! are the same path stated once, so the failure the spike measured - a binary
//! reporting an identity for bytes it no longer contains - cannot be
//! reintroduced by editing one list and forgetting the other.
//!
//! ## What it refuses
//!
//! - A directive of its own: every line is one inventory entry, in inventory
//!   order, so a missing line means a missing entry and a test can say which.
//! - A glob: Cargo states paths, and a pattern would hide what is watched.
//! - A deduplicated line: a duplicate is visible evidence of a duplicate entry,
//!   and hiding it would hide the defect.
//!
//! Implementation detail: `Files`, `Directories`, `References` and
//! `Environment` are read by `Fn` alone.

/// The Cargo directives one inventory produces.
pub fn Fn(Inventory:&super::Struct) -> Vec<String> {
	let mut Out:Vec<String> = Vec::new();

	for Each in Inventory
		.Files
		.iter()
		.chain(Inventory.Directories.iter())
		.chain(Inventory.References.iter())
	{
		Out.push(format!("cargo:rerun-if-changed={Each}"));
	}

	for Each in &Inventory.Environment {
		Out.push(format!("cargo:rerun-if-env-changed={Each}"));
	}

	Out
}
