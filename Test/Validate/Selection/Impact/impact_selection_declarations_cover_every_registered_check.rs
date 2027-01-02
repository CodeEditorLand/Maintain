//! # Test::Validate::Selection::Impact::impact_selection_declarations_cover_every_registered_check: Impact selection declarations cover every registered check.

/// Impact selection declarations cover every registered check.
#[test]
fn impact_selection_declarations_cover_every_registered_check() {

	for Validator in LibraryMaintain::Registry::Validators::Fn() {
		assert!(
			!Validator.Inputs.is_empty(),

			"validator {} declares no inputs",

			Validator.Name
		);
	}

	for Gate in LibraryMaintain::Registry::Derivation::Gates::Fn() {
		assert!(
			!Gate.Inputs.is_empty(),

			"derivation gate {} declares no inputs",

			Gate.Name
		);
	}

	let Named = ::VerificationMatrix::Registry::Gate_Inputs();

	assert!(!Named.is_empty());

	for Gate in Named {
		assert!(
			!Gate.Inputs.is_empty(),

			"named gate {} declares no inputs",

			Gate.Name
		);
	}
}
