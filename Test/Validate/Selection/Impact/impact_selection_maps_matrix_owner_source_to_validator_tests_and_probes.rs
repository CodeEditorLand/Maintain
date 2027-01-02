//! # Test::Validate::Selection::Impact::impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes: Impact selection maps matrix owner source to validator tests and probes.

/// Impact selection maps matrix owner source to validator tests and probes.
#[test]
fn impact_selection_maps_matrix_owner_source_to_validator_tests_and_probes() {

	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Silent_Failure.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Names(&Plan.Validators).iter().any(|Each| Each == "silent-failure"),

		"silent-failure must be selected: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Validators.len() < LibraryMaintain::Registry::Validators::Fn().len(),

		"declared inputs must narrow the selection below the full validator registry"
	);

	assert!(
		Plan.Rows.iter().any(|Each| {
			Each.Name == "bugclass.silent-failure"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Silent_Failure.rs")

						&& Reason.contains("matches matrix row")
				})
		}),

		"{:?}",

		Plan.Rows
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "silent-failure"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("bugclass.silent-failure"))
		}),

		"{:?}",

		Plan.Validators
	);

	assert!(
		Plan.Unit_Tests.iter().any(|Each| {
			Each.Name
				== "Element/Maintain/Test/Validate/Validator/Scan/silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline.rs#silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline"
		}),

		"{:?}",

		Plan.Unit_Tests
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
use crate::Support::Selection::Names::Fn as Names;
