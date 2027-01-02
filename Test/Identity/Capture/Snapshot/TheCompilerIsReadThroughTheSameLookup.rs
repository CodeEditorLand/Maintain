//! # Test::Identity::Capture::Snapshot::TheCompilerIsReadThroughTheSameLookup: assert a compiler lookup that fails is refused as a command error naming the compiler path

/// Assert a compiler lookup that fails is refused as a command error naming
/// the compiler path.
#[test]
fn TheCompilerIsReadThroughTheSameLookup() {
	match Configuration::Read::Fn(
		Schema::IdentitySchema::Current,
		Profile::IdentityProfile::Declared,
		&crate::Support::InventoryOf::Fn(),
		|Name| {
			match Name {
				"RUSTC" => Some("/nonexistent/rustc-maintain".to_string()),

				_ => crate::Support::Environment::Fn(Name),
			}
		},
	) {
		Err(Error::IdentityErrorEnum::Command(Reason)) => {
			assert!(Reason.contains("/nonexistent/rustc-maintain"), "{Reason}");
		},

		Err(Each) => panic!("the refusal named something else: {Each:?}"),

		Ok(_) => panic!("the compiler was not the one the lookup stated"),
	}
}

use Identity::{Capture, Configuration, Error, Profile, Schema, Snapshot};
