//! # Test::Identity::Query::Cases::ARepeatedQueryIsMemoised: Assert a repeated query on one database returns the same key.

/// Assert a repeated query on one database returns the same key.
#[test]
fn ARepeatedQueryIsMemoised() {

	let Each = crate::Support::Record::Fn();

	let mut Database = Database::Store::DatabaseStoreRow::default();

	let Input = Input::QueryInputRow::new(&Database, Each);

	assert_eq!(
		Build::Fn(&Database, Input).clone(),

		Build::Fn(&Database, Input).clone()
	);
}

use ::Query::{
	Build,
	Input,
};

use Store::Inventory::Query::Database;
