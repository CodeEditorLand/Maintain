//! # Test::Validate::Selection::Impact::impact_selection_falls_back_to_full_matrix_for_unmapped_file: Impact selection falls back to full matrix for unmapped file.

/// Impact selection falls back to full matrix for unmapped file.
#[test]
fn impact_selection_falls_back_to_full_matrix_for_unmapped_file() {

	let Unmapped = "Script/Unmapped_Example.rs";

	let Plan = Impact(&[Unmapped]);

	assert_eq!(Plan.Mode, Select::Mode::Full_Fallback);

	assert_eq!(Plan.Unmapped, vec![Unmapped.to_string()]);

	assert_eq!(
		Plan.Validators.len(),

		LibraryMaintain::Registry::Validators::Fn().len()
	);

	assert_eq!(
		Plan.Validators.len(),

		LibraryMaintain::Validate::Registry::All().len()
	);

	assert!(!Plan.Unit_Tests.is_empty());

	assert_eq!(Plan.Scenarios.len(), ::Scenario::Builtin::Identifiers().len());

	assert!(
		Plan.Validators.iter().all(|Each| {
			Each.Reasons.iter().any(|Reason| {
				Reason.contains("full-matrix fallback")

					&& Reason.contains(Unmapped)
			})
		}),

		"every fallback validator must explain the unmapped file"
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
