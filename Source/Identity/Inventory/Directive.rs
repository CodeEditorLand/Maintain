//! # Identity::Inventory::Directive: the inventory, said the way Cargo reads it
//!
//! ## What this is
//!
//! One function from an inventory to the `cargo:` lines that make a build
//! script rerun when any of it moves: a `rerun-if-changed` line for every
//! declared file, directory and repository reference, and a
//! `rerun-if-env-changed` line for every environment name the caller sets.
//!
//! ## Why it exists
//!
//! This is the only place the mapping exists. A watched path and a hashed path
//! are the same path stated once, so the failure the spike measured - a binary
//! reporting an identity for bytes it no longer contains - cannot be
//! reintroduced by editing one list and forgetting the other.
//!
//! The environment lines are filtered by class rather than emitted for every
//! name, because Cargo sets `TARGET`, `HOST`, `PROFILE`, `OPT_LEVEL`, `DEBUG`
//! and `CARGO_CFG_*` for the script on every build: a directive for one of them
//! claims a dependency that does not exist. Those values still enter the record
//! through the reader - the identity moves when the target does - and only the
//! external class is watched.
//!
//! ## What it refuses
//!
//! - A directive of its own: every line is one inventory entry, in inventory
//!   order, so a missing line means a missing entry and a test can say which.
//! - A glob: Cargo states paths, and a pattern would hide what is watched.
//! - A deduplicated line: a duplicate is visible evidence of a duplicate entry,
//!   and hiding it would hide the defect.
//! - A watched Cargo value: an entry whose class is `Cargo` emits nothing,
//!   because Cargo already reruns the script for its own values.
//! - A watched absence: a recorded absent path emits nothing, because Cargo
//!   treats a declared path that does not exist as stale on every build - a
//!   probe with one missing `rerun-if-changed` path reran the script twice in a
//!   row - and the nearest directory containing one is the package root or
//!   above, where watching it would loop on `Target/`. The absence is still
//!   declared, so it is in the identity and creating it moves the key; it is
//!   simply not itself a trigger.
//!
//! Implementation detail: the four path lists and the environment list are read
//! by `Fn` alone.

use super::Class;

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
		match Each.Class {
			Class::Enum::External => {
				Out.push(format!("cargo:rerun-if-env-changed={}", Each.Name));
			},

			Class::Enum::Cargo => {},
		}
	}

	Out
}
