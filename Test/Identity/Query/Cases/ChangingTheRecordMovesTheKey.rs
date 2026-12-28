//! # Test::Identity::Query::Cases::ChangingTheRecordMovesTheKey: Assert changing the record moves the key and still equals the pure

/// Assert changing the record moves the key and still equals the pure
/// fingerprint.
#[test]
fn Fn() {

	let Each = crate::Support::Record::Fn();

	let mut Database = Database::Store::Struct::default();

	let Input = Input::Struct::new(&Database, Each.clone());

	let Before = Build::Fn(&Database, Input).clone();

	let Moved =
		Identity::Struct { Version:"0.0.2".to_string(), ..Each.clone() };

	Input.set_Record(&mut Database).to(Moved.clone());

	let After = Build::Fn(&Database, Input).clone();

	assert_ne!(Before, After);

	assert_eq!(After.clone(), Fingerprint::Fn(&Moved));
}

use salsa::Setter;

use LibraryMaintain::{
	Identity::{Capture, Fingerprint},
	Query::{Build, Input},
};

use Store::Inventory::Query::Database;
