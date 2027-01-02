//! # Test::Identity::Capture::Product::ProductAndVersionComeFromCargo: assert the record names the current schema, `Maintain` and version `0.0.1`

/// Assert the record names the current schema, `Maintain` and version
/// `0.0.1`.
#[test]
fn ProductAndVersionComeFromCargo() {
	let Each = crate::Support::Captured::Fn();

	assert_eq!(Each.Schema, Schema::IdentitySchema::Current);

	assert_eq!(Each.Product, "Maintain");

	assert_eq!(Each.Version, "0.0.1");
}

use Identity::{Capture, Schema};
