//! # Test::Identity::Capture::Snapshot::SnapshotReadsThisCheckout: Assert the snapshot of this package is read without error.

/// Assert the snapshot of this package is read without error.
#[test]
fn SnapshotReadsThisCheckout() {

	match Snapshot::Read::Fn(&crate::Support::InventoryOf::Fn()) {
		Ok(_) => {},

		Err(Each) => panic!("the snapshot refused: {Each:?}"),
	}
}

use Identity::{
	Capture,
	Snapshot,
};
