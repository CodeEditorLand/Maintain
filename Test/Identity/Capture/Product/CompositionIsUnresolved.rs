//! # Test::Identity::Capture::Product::CompositionIsUnresolved: Assert composition is `Unresolved` and carries no digest.

/// Assert composition is `Unresolved` and carries no digest.
#[test]
fn CompositionIsUnresolved() {

	let Each = crate::Support::Captured::Fn();

	assert!(matches!(Each.Composition, Coverage::IdentityCoverageEnum::Unresolved));

	assert!(Each.Composition.Digest().is_none());
}

use Identity::{
	Capture,
	Coverage,
	Digest,
};
