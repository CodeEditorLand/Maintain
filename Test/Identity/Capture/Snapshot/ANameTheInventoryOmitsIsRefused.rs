//! # Test::Identity::Capture::Snapshot::ANameTheInventoryOmitsIsRefused: Assert a required name the inventory omits is refused with a reason

/// Assert a required name the inventory omits is refused with a reason
/// naming it.
#[test]
fn Fn() {

	let mut Inventory = crate::Support::InventoryOf::Fn();

	Inventory.Environment.retain(|Each| Each.Name != "TARGET");

	match Configuration::Read::Fn(
		Schema::Type::Current,

		Profile::Enum::Declared,

		&Inventory,

		Environment,
	) {
		Err(Error::Enum::Refused(Reason)) => {
			assert!(Reason.contains("TARGET"), "{Reason}");
		},

		Err(Each) => panic!("the refusal named something else: {Each:?}"),

		Ok(_) => panic!("the reader stated a target the inventory omits"),
	}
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

use crate::Support::Environment::Fn as Environment;
