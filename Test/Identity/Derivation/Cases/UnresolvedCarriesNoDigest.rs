//! # Test::Identity::Derivation::Cases::UnresolvedCarriesNoDigest: Assert the unresolved vector case reports `Unresolved` with no digest.

/// Assert the unresolved vector case reports `Unresolved` with no digest.
#[test]
fn UnresolvedCarriesNoDigest() {
	let Each = Cases()
		.into_iter()
		.find(|Each| Each.Name == "Unresolved")
		.expect("the unresolved case");

	assert!(matches!(
		Each.Identity.Composition,
		Coverage::IdentityCoverageEnum::Unresolved
	));

	assert!(Each.Identity.Composition.Digest().is_none());
}

use Identity::Coverage;

use crate::Support::Cases::Fn as Cases;
