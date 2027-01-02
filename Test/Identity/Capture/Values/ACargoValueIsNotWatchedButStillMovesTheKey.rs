//! # Test::Identity::Capture::Values::ACargoValueIsNotWatchedButStillMovesTheKey: assert a Cargo-set value is not watched as an environment directive, the external variables are watched, and changing it moves the key

/// Assert a Cargo-set value is not watched as an environment directive, the
/// external variables are watched, and changing it moves the key.
#[test]
fn ACargoValueIsNotWatchedButStillMovesTheKey() {
	let Inventory = crate::Support::InventoryOf::Fn();

	let Lines = Inventory::Directive::Fn(&Inventory);

	assert!(
		!Lines.iter().any(|Each| Each == "cargo:rerun-if-env-changed=TARGET"),
		"Cargo sets TARGET, so a directive for it claims a dependency that is \
		 not one"
	);

	for Each in ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC"] {
		assert!(
			Lines.iter().any(|Line| {
				Line == &format!("cargo:rerun-if-env-changed={Each}")
			}),
			"{Each} is set from outside Cargo, so it is watched"
		);
	}

	assert_ne!(
		Configuration::Read::Fn(
			Schema::IdentitySchema::Current,
			Profile::IdentityProfile::Declared,
			&Inventory,
			Environment,
		)
		.expect("the configuration is stated")
		.1
		.Digest(),
		Configuration::Read::Fn(
			Schema::IdentitySchema::Current,
			Profile::IdentityProfile::Declared,
			&Inventory,
			|Name| {
				match Name {
					"TARGET" => Some("x86_64-unknown-linux-gnu".to_string()),

					_ => crate::Support::Environment::Fn(Name),
				}
			},
		)
		.expect("the configuration is stated")
		.1
		.Digest()
	);
}

use Identity::{Capture, Configuration, Digest, Inventory, Profile, Schema};

use crate::Support::Environment::Fn as Environment;
