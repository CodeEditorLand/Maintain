//! # Test::Validate::Selection::Impact::impact_selection_maps_generator_output_to_declared_validator_input: Impact selection maps generator output to declared validator input.

/// Impact selection maps generator output to declared validator input.
#[test]
fn impact_selection_maps_generator_output_to_declared_validator_input() {
	let Plan = Impact(&["Element/Common/TypeScript/Generated/ObjectOwnership.ts"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Maintain.Codegen.ObjectOwnership"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("ObjectOwnership.ts") && Reason.contains("output")
				})
		}),
		"ObjectOwnership.ts must select Maintain.Codegen.ObjectOwnership: {:?}",
		Plan.Generators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "object-ownership"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Maintain.Codegen.ObjectOwnership")
						&& Reason.contains("declared file input")
						&& Reason.contains("ObjectOwnership.ts")
				})
		}),
		"generator output must map to the validator declaring it: {:?}",
		Plan.Validators
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
