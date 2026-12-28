//! # Test::Gate::Gate::MissingEffectClaimsFactIsRefused: An absent effectClaims fact is refused, never silently reused.

/// An absent effectClaims fact is refused, never silently reused.
#[test]
fn Fn() {

	let Missing = std::env::temp_dir().join(format!(
		"land-effect-claims-missing-{}.json",

		std::process::id()
	));

	let _ = std::fs::remove_file(&Missing);

	let Error =
	LibraryMaintain::Build::Transaction::Mountain::Fact::EffectClaims::Require_Fact::Fn(&Missing)
			.expect_err("an absent effectClaims fact must be refused");

	assert!(
		Error.contains("effect claim facts absent"),

		"unexpected refusal: {Error}"
	);
}

use LibraryMaintain::Gate;
