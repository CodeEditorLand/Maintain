//! # Test::Identity::Query::Cases::TheQueryAgreesWithTheKernel: Assert a query over a fresh database equals the pure fingerprint.

/// Assert a query over a fresh database equals the pure fingerprint.
#[test]
fn TheQueryAgreesWithTheKernel() {

	let Each = crate::Support::Record::Fn();

	let mut Database = Database::Store::DatabaseStoreRow::default();

	let Input = Input::QueryInputRow::new(&Database, Each.clone());

	assert_eq!(Build::Fn(&Database, Input).clone(), Fingerprint::Fn(&Each));
}

use ::Query::{
	Build,
	Input,
};

use LibraryMaintain::Identity::Fingerprint;

use Store::Inventory::Query::Database;
