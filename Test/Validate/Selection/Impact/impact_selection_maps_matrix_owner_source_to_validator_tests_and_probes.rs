//! # Test::Validate::Selection::Impact::impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes: Impact selection maps matrix row source to validator tests and probes.

/// Impact selection maps matrix row source to validator tests and probes.
#[test]
fn impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes() {
	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Derivations.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Names(&Plan.Validators).iter().any(|Each| Each == "derivations"),
		"derivations must be selected: {:?}",
		Plan.Validators
	);

	assert!(
		Plan.Validators.len()
			< LibraryMaintain::Registry::Validators::Fn().len(),
		"declared inputs must narrow the selection below the full validator registry"
	);

	assert!(
		Plan.Rows.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Derivations.rs")
						&& Reason.contains("matches matrix row")
				})
		}),
		"{:?}",
		Plan.Rows
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("declared by matrix row derivations"))
		}),
		"{:?}",
		Plan.Validators
	);

	assert!(
		Plan.Unit_Tests.iter().any(|Each| {
			Each.Name
				== "Element/Maintain/Test/Derivation/Registration.rs#RegistryDrivesValidatorsGatesAndCLIVerbs"
		}),
		"{:?}",
		Plan.Unit_Tests
	);

	assert!(
		Plan.Unit_Tests.iter().any(|Each| {
			Each.Name
				== "Element/Maintain/Test/Validate/Validator/Ownership/derivations_flags_missing_ledger_and_fact_problems.rs#derivations_flags_missing_ledger_and_fact_problems"
		}),
		"{:?}",
		Plan.Unit_Tests
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::{Impact::Fn as Impact, Names::Fn as Names};
