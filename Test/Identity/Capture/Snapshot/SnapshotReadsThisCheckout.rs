//! # Test::Identity::Capture::Snapshot::SnapshotReadsThisCheckout: Assert the snapshot of this package is read without error.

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

/// Assert the snapshot of this package is read without error.
#[test]
fn Fn() {
	match Snapshot::Read::Fn(&crate::Support::InventoryOf::Fn()) {
		Ok(_) => {},

		Err(Each) => panic!("the snapshot refused: {Each:?}"),
	}
}
