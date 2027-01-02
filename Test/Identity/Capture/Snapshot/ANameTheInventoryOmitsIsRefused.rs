//! # Test::Identity::Capture::Snapshot::ANameTheInventoryOmitsIsRefused: assert a required name the inventory omits is refused with a reason naming it

/// Assert a required name the inventory omits is refused with a reason
/// naming it.
#[test]
fn ANameTheInventoryOmitsIsRefused() {
	let mut Inventory = crate::Support::InventoryOf::Fn();

	Inventory.Environment.retain(|Each| Each.Name != "TARGET");

	match Configuration::Read::Fn(
		Schema::IdentitySchema::Current,
		Profile::IdentityProfile::Declared,
		&Inventory,
		Environment,
	) {
		Err(Error::IdentityErrorEnum::Refused(Reason)) => {
			assert!(Reason.contains("TARGET"), "{Reason}");
		},

		Err(Each) => panic!("the refusal named something else: {Each:?}"),

		Ok(_) => panic!("the reader stated a target the inventory omits"),
	}
}

use Identity::{
	Capture,
	Configuration,
	Error,
	Inventory,
	Profile,
	Schema,
	Snapshot,
};

use crate::Support::Environment::Fn as Environment;
