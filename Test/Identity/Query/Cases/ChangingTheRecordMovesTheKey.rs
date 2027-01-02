//! # Test::Identity::Query::Cases::ChangingTheRecordMovesTheKey: assert changing the record moves the key and still equals the pure fingerprint

/// Assert changing the record moves the key and still equals the pure
/// fingerprint.
#[test]
fn ChangingTheRecordMovesTheKey() {
	let Each = crate::Support::Record::Fn();

	let mut Database = Database::Store::DatabaseStoreRow::default();

	let Input = Input::QueryInputRow::new(&Database, Each.clone());

	let Before = Build::Fn(&Database, Input).clone();

	let Moved = Identity::IdentityIdentity {
		Version: "0.0.2".to_string(),
		..Each.clone()
	};

	Input.set_Record(&mut Database).to(Moved.clone());

	let After = Build::Fn(&Database, Input).clone();

	assert_ne!(Before, After);

	assert_eq!(After.clone(), Fingerprint::Fn(&Moved));
}

use ::Query::{Build, Input};
use LibraryMaintain::Identity::Fingerprint;
use Store::Inventory::Query::Database;
