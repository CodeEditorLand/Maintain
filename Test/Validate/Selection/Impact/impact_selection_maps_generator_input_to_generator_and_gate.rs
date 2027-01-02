//! # Test::Validate::Selection::Impact::impact_selection_maps_generator_input_to_generator_and_gate: Impact selection maps generator input to generator and gate.

/// Impact selection maps generator input to generator and gate.
#[test]
fn impact_selection_maps_generator_input_to_generator_and_gate() {

	let Plan =
		Impact(&["Element/Common/Configuration/Source/Endpoint/Table.rs"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Maintain.Codegen.Endpoint"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Endpoint/Table.rs")

						&& Reason.contains("input")
				})
		}),

		"{:?}",

		Plan.Generators
	);

	assert!(
		Plan.Gates.iter().any(|Each| Each.Name == "CodegenCheck"),

		"{:?}",

		Plan.Gates
	);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "CodegenCheck"
				&& Each
					.Reasons
					.iter()
					.any(|Reason| Reason.contains("Maintain.Codegen.Endpoint"))
		}),

		"{:?}",

		Plan.Gates
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
