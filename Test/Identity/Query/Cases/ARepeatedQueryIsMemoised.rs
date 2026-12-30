//! # Test::Identity::Query::Cases::ARepeatedQueryIsMemoised: Assert a repeated query on one database returns the same key.

/// Assert a repeated query on one database returns the same key.
#[test]
fn Fn() {
	let Each = crate::Support::Record::Fn();

	let mut Database = Database::Store::Struct::default();

	let Input = Input::Struct::new(&Database, Each);

	assert_eq!(
		Build::Fn(&Database, Input).clone(),
		Build::Fn(&Database, Input).clone()
	);
}

use ::Query::Setter;
use ::Query::{Build, Input};
use LibraryMaintain::Identity::{Capture, Fingerprint};
use Store::Inventory::Query::Database;
