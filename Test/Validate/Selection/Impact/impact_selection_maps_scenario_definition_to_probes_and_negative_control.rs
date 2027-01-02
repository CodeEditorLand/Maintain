//! # Test::Validate::Selection::Impact::impact_selection_maps_scenario_definition_to_probes_and_negative_control: Impact selection maps scenario definition to probes and negative control.

/// Impact selection maps scenario definition to probes and negative control.
#[test]
fn impact_selection_maps_scenario_definition_to_probes_and_negative_control() {

	let Plan = Impact(&[
		"Element/Maintain/Scenario/Source/Definition/ConformanceStatusBar.toml",
	]);

	assert_eq!(Plan.Mode, Select::Mode::Selected);

	let Scenarios = Names(&Plan.Scenarios);

	assert!(
		Scenarios.iter().any(|Each| Each == "conformance-statusbar-prettier"),

		"{Scenarios:?}"
	);

	assert!(
		Scenarios.iter().any(|Each| Each == "runner-negative-control"),

		"{Scenarios:?}"
	);

	let Probes = Names(&Plan.Probes);

	assert!(
		Probes.iter().any(|Each| {
			Each == "conformance-statusbar-prettier#status-item-once"
		}),

		"{Probes:?}"
	);

	assert!(
		Probes.iter().any(|Each| {
			Each == "conformance-statusbar-prettier#statusbar-duplicates-absent"
		}),

		"{Probes:?}"
	);

	assert!(
		Plan.Scenarios.iter().any(|Each| {
			Each.Name == "conformance-statusbar-prettier"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("ConformanceStatusBar.toml")

						&& Reason.contains("definition")
				})
		}),

		"{:?}",

		Plan.Scenarios
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Selection::Impact::Fn as Impact;
use crate::Support::Selection::Names::Fn as Names;
