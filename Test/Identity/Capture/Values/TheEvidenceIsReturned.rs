//! # Test::Identity::Capture::Values::TheEvidenceIsReturned: assert the returned evidence matches the record's revision and configuration digests and the inventory's lockfile

/// Assert the returned evidence matches the record's revision and
/// configuration digests and the inventory's lockfile.
#[test]
fn TheEvidenceIsReturned() {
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
			Profile::IdentityProfile::Declared,
			&Snapshot
		)
	);

	assert_eq!(
		Record.Configuration.Digest().expect("a configuration digest"),
		&Identity::Configuration::Digest::Fn(
			Record.Schema,
			Profile::IdentityProfile::Declared,
			&Configuration
		)
	);

	assert_eq!(Evidence.Lock, Inventory.Lock);
}

use Identity::{
	Capture,
	Configuration,
	Digest,
	Inventory,
	Profile,
	Schema,
	Snapshot,
};

use crate::Support::Environment::Fn as Environment;
