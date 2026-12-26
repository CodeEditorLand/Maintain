//! # Test::Identity::Capture::Snapshot::TheReaderAsksOnlyForTheDeclaredNames: Assert the reader asks for exactly the environment names the inventory

/// Assert the reader asks for exactly the environment names the inventory
/// declares.
#[test]
fn Fn() {

	let Inventory = crate::Support::InventoryOf::Fn();

	let Asked:RefCell<Vec<String>> = RefCell::new(Vec::new());

	let _ = Configuration::Read::Fn(
		Schema::Type::Current,

		Profile::Enum::Declared,

		&Inventory,

		|Name| {
			Asked.borrow_mut().push(Name.to_string());

			crate::Support::Environment::Fn(Name)
		},
	);

	let mut Asked = Asked.into_inner();

	Asked.sort();

	let mut Declared:Vec<String> =
		Inventory.Environment.iter().map(|Each| Each.Name.clone()).collect();

	Declared.sort();

	assert_eq!(
		Asked, Declared,

		"the reader asks for exactly the declared names"
	);
}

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
