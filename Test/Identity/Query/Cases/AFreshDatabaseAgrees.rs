//! # Test::Identity::Query::Cases::AFreshDatabaseAgrees: Assert two fresh databases return the same key for the same record.

/// Assert two fresh databases return the same key for the same record.
#[test]
fn Fn() {

	let Each = crate::Support::Record::Fn();

	let mut First = Database::Store::Struct::default();

	let mut Second = Database::Store::Struct::default();

	let One = Input::Struct::new(&First, Each.clone());

	let Other = Input::Struct::new(&Second, Each.clone());

	assert_eq!(Build::Fn(&First, One), Build::Fn(&Second, Other));
}

use salsa::Setter;

use LibraryMaintain::{
	Identity::{Capture, Fingerprint},
	Query::{Build, Input},
};

use Store::Inventory::Query::Database;
