//! # Test::Validate::Selection::Impact::impact_selection_maps_generator_output_to_declared_validator_input: Impact selection maps generator output to declared validator input.

/// Impact selection maps generator output to declared validator input.
#[test]
fn impact_selection_maps_generator_output_to_declared_validator_input() {

	let Plan = Impact(&["Element/Wind/Source/Configuration/Defines.ts"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Maintain.Codegen.Sync"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Defines.ts") && Reason.contains("output")
				})
		}),

		"Defines.ts must select Maintain.Codegen.Sync: {:?}",

		Plan.Generators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "defines"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Maintain.Codegen.Sync")

						&& Reason.contains("declared file input")

						&& Reason.contains("Defines.ts")
				})
		}),

		"generator output must map to the validator declaring it: {:?}",

		Plan.Validators
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
