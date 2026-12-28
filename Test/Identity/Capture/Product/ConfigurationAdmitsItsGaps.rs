//! # Test::Identity::Capture::Product::ConfigurationAdmitsItsGaps: Assert configuration coverage is `Partial` with a 64-character digest.

/// Assert configuration coverage is `Partial` with a 64-character digest.
#[test]
fn Fn() {

	let Each = crate::Support::Captured::Fn();

	assert!(matches!(Each.Configuration, Coverage::Enum::Partial(_)));

	assert_eq!(
		Each.Configuration
			.Digest()
			.expect("a partial configuration still has a digest")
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
