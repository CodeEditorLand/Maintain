//! # Test::Validate::Selection::Impact::impact_selection_narrows_broad_generator_change_to_declared_checks: Impact selection narrows broad generator change to declared checks.

/// Impact selection narrows broad generator change to declared checks.
#[test]
fn impact_selection_narrows_broad_generator_change_to_declared_checks() {

	let Plan = Impact(&[
		"Element/Maintain/Configuration/Source/Codegen/Engine/Run.rs",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	assert!(Plan.Unmapped.is_empty(), "{:?}", Plan.Unmapped);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Codegen")

						&& Reason.contains("declared file input")
				})
		}),

		"declared generator input must select derivations: {:?}",

		Plan.Validators
	);

	assert!(
		Plan.Gates.iter().any(|Each| {
			Each.Name == "CodegenCheck"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Codegen")

						&& Reason.contains("declared file input")
				})
		}),

		"declared generator input must select CodegenCheck: {:?}",

		Plan.Gates
	);

	assert!(
		Plan.Validators.len() < LibraryMaintain::Registry::Validators::Fn().len(),

		"a broad generator change must narrow below the full validator registry"
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
