//! # Test::Watch::Scenario::ScenarioOutcomesFoldRunnerErrorsIntoScenarioGateOutcomes: scenario outcomes fold runner errors into scenario gate outcomes.

/// Scenario outcomes fold runner errors into scenario gate outcomes.
#[test]
fn ScenarioOutcomesFoldRunnerErrorsIntoScenarioGateOutcomes() {
	let Root = Repo_Root();

	assert!(
		LibraryMaintain::Build::Watch::Scenario_Outcomes::Fn(&Root, &[], false)
			.is_empty()
	);

	let Outcomes = LibraryMaintain::Build::Watch::Scenario_Outcomes::Fn(
		&Root,
		&[String::from("unknown-watch-scenario")],
		true,
	);

	assert_eq!(Outcomes.len(), 1);

	assert_eq!(Outcomes[0].Name, "Scenario:unknown-watch-scenario");

	assert!(!Outcomes[0].Passed);

	assert!(Outcomes[0].Detail.contains("unknown scenario"));
}

use crate::Support::Repo_Root::Fn as Repo_Root;
