//! # Test::Gate::Gate::MissingEffectClaimsFactIsRefused: An absent effectClaims fact is refused, never silently reused.

/// An absent effectClaims fact is refused, never silently reused.
#[test]
fn Fn() {
	let Missing = TestSupport::Scratch::File::Fn(
		"land-effect-claims-missing",
		"fact",
		"json",
	);

	let Error =
	MountainComposition::Fact::EffectClaims::Require_Fact::Fn(&Missing)
			.expect_err("an absent effectClaims fact must be refused");

	assert!(
		Error.contains("effect claim facts absent"),
		"unexpected refusal: {Error}"
	);
}

use LibraryMaintain::Gate;
