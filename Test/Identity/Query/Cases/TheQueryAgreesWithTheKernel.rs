//! # Test::Identity::Query::Cases::TheQueryAgreesWithTheKernel: Assert a query over a fresh database equals the pure fingerprint.

/// Assert a query over a fresh database equals the pure fingerprint.
#[test]
fn Fn() {

	let Each = crate::Support::Record::Fn();

	let mut Database = Database::Store::Struct::default();

	let Input = Input::Struct::new(&Database, Each.clone());

	assert_eq!(Build::Fn(&Database, Input).clone(), Fingerprint::Fn(&Each));
}

use salsa::Setter;

use LibraryMaintain::{
	Identity::{Capture, Fingerprint},
	Query::{Build, Input},
};

use Store::Inventory::Query::Database;
