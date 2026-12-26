//! # Test::Identity::Capture::Product::CompositionIsUnresolved: Assert composition is `Unresolved` and carries no digest.

/// Assert composition is `Unresolved` and carries no digest.
#[test]
fn Fn() {

	let Each = crate::Support::Captured::Fn();

	assert!(matches!(Each.Composition, Coverage::Enum::Unresolved));

	assert!(Each.Composition.Digest().is_none());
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
