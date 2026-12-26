//! # Test::Identity::Capture::Values::TheEvidenceIsReturned: Assert the returned evidence matches the record's revision and

/// Assert the returned evidence matches the record's revision and
/// configuration digests and the inventory's lockfile.
#[test]
fn Fn() {

	let Inventory = crate::Support::InventoryOf::Fn();

	let (Record, Evidence) = Capture::Fn(&Inventory, Environment)
		.expect("the capture reads this package");

	let Snapshot = Evidence.Snapshot.expect("the snapshot was read");

	let Configuration =
		Evidence.Configuration.expect("the configuration was read");

	assert_eq!(
		Record.Revision.Digest().expect("a revision digest"),

		&Identity::Snapshot::Digest::Fn(
			Record.Schema,

			Profile::Enum::Declared,

			&Snapshot
		)
	);

	assert_eq!(
		Record.Configuration.Digest().expect("a configuration digest"),

		&Identity::Configuration::Digest::Fn(
			Record.Schema,

			Profile::Enum::Declared,

			&Configuration
		)
	);

	assert_eq!(Evidence.Lock, Inventory.Lock);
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
