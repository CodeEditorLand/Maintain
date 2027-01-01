//! # Test::Identity::Query::Cases::AFreshDatabaseAgrees: Assert two fresh databases return the same key for the same record.

/// Assert two fresh databases return the same key for the same record.
#[test]
fn AFreshDatabaseAgrees() {

	let Each = crate::Support::Record::Fn();

	let mut First = Database::Store::DatabaseStoreRow::default();

	let mut Second = Database::Store::DatabaseStoreRow::default();

	let One = Input::QueryInputRow::new(&First, Each.clone());

	let Other = Input::QueryInputRow::new(&Second, Each.clone());

	assert_eq!(Build::Fn(&First, One), Build::Fn(&Second, Other));
}

use ::Query::{
	Build,
	Input,
};

use Store::Inventory::Query::Database;
