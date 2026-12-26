//! # Test::Identity::Capture::Snapshot::TheInventoryDeclaresWhatTheCaptureReads: Assert the inventory declares the lockfile, `Source` directory,

/// Assert the inventory declares the lockfile, `Source` directory,
/// references, directives and a revision digest the capture reads.
#[test]
fn Fn() {

	let Inventory = crate::Support::InventoryOf::Fn();

	let (Record, _) = Capture::Fn(&Inventory, Environment)
		.expect("the capture reads this package");

	let Lines = Inventory::Directive::Fn(&Inventory);

	assert!(Inventory.Files.iter().any(|Each| Each.ends_with("Cargo.lock")));

	assert!(Inventory.Directories.iter().any(|Each| Each == "Source"));

	assert!(!Inventory.References.is_empty());

	assert!(Inventory.Lock.is_some());

	assert!(Lines.iter().any(|Each| Each == "cargo:rerun-if-changed=Source"));

	assert!(Lines.iter().any(|Each| {
		Each.contains("Cargo.lock")

			&& Each.starts_with("cargo:rerun-if-changed=")
	}));

	assert!(Record.Revision.Digest().is_some());
}

use std::cell::RefCell;

use Identity::{
	Capture,
	Configuration,
	Coverage,
	Dependency,
	Digest,
	Error,
	Fingerprint,
	Inventory,
	Profile,
	Schema,
	Snapshot,
	Struct,
};

use crate::Support::Environment::Fn as Environment;
