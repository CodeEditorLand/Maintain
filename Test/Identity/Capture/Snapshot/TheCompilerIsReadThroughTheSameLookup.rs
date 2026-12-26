//! # Test::Identity::Capture::Snapshot::TheCompilerIsReadThroughTheSameLookup: Assert a compiler lookup that fails is refused as a command error naming

/// Assert a compiler lookup that fails is refused as a command error naming
/// the compiler path.
#[test]
fn Fn() {

	match Configuration::Read::Fn(
		Schema::Type::Current,

		Profile::Enum::Declared,

		&crate::Support::InventoryOf::Fn(),

		|Name| {
			match Name {
				"RUSTC" => Some("/nonexistent/rustc-maintain".to_string()),

				_ => crate::Support::Environment::Fn(Name),
			}
		},
	) {
		Err(Error::Enum::Command(Reason)) => {
			assert!(Reason.contains("/nonexistent/rustc-maintain"), "{Reason}");
		},

		Err(Each) => panic!("the refusal named something else: {Each:?}"),

		Ok(_) => panic!("the compiler was not the one the lookup stated"),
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
