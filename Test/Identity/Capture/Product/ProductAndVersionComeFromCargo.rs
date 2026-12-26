//! # Test::Identity::Capture::Product::ProductAndVersionComeFromCargo: Assert the record names the current schema, `Maintain` and version

/// Assert the record names the current schema, `Maintain` and version
/// `0.0.1`.
#[test]
fn Fn() {

	let Each = crate::Support::Captured::Fn();

	assert_eq!(Each.Schema, Schema::Type::Current);

	assert_eq!(Each.Product, "Maintain");

	assert_eq!(Each.Version, "0.0.1");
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
