//! # Test::Validate::Selection::Impact::impact_selection_maps_declared_validator_input_without_full_fallback: Impact selection maps declared validator input without full fallback.

/// Impact selection maps declared validator input without full fallback.
#[test]
fn impact_selection_maps_declared_validator_input_without_full_fallback() {

	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Validate/Check/Defines.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "defines"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Defines.rs")

						&& Reason.contains("declared file input")
				})
		}),

		"declared validator input must select defines: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Validators.len() < LibraryMaintain::Registry::Validators::Fn().len(),

		"declared inputs must narrow a validator source change below the full registry"
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
