//! # Test::Validate::Selection::Impact::impact_selection_maps_ledger_input_to_validators: Impact selection maps ledger input to validators.

/// Impact selection maps ledger input to validators.
#[test]
fn impact_selection_maps_ledger_input_to_validators() {

	let Plan = Impact(&["Element/Mountain/tauri.conf.json"]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Validators = Names(&Plan.Validators);

	for Expected in ["derivations", "tauri-surface", "build-config"] {
		assert!(
			Validators.iter().any(|Each| Each == Expected),

			"expected validator {Expected}; got {Validators:?}"
		);
	}

	assert!(
		Plan.Generators.iter().any(|Each| {
			Each.Name == "Rest.Fact.TauriConfig"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("tauri.conf.json")

						&& Reason.contains("input")
				})
		}),

		"{:?}",

		Plan.Generators
	);

	assert!(
		Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Rest.Fact.TauriConfig")

						&& Reason.contains("resolves to validator")
				})
		}),

		"{:?}",

		Plan.Validators
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
use crate::Support::Selection::Names::Fn as Names;
