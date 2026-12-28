//! # Test::Identity::Capture::Product::DependencyIsTheLockfile: Assert dependency coverage is `Complete` with a 64-character digest.

/// Assert dependency coverage is `Complete` with a 64-character digest.
#[test]
fn Fn() {

	let Each = crate::Support::Captured::Fn();

	assert!(matches!(Each.Dependency, Coverage::Enum::Complete(_)));

	assert_eq!(
		Each.Dependency
			.Digest()
			.expect("a complete dependency has a digest")
			.Text()
			.len(),

		64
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
