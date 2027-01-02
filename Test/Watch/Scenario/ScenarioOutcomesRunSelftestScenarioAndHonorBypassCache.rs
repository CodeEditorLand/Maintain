//! # Test::Watch::Scenario::ScenarioOutcomesRunSelftestScenarioAndHonorBypassCache: scenario outcomes run the selftest scenario and honor the bypass cache.

/// Scenario outcomes run the selftest scenario and honor the bypass cache.
#[test]
fn ScenarioOutcomesRunSelftestScenarioAndHonorBypassCache() {
	let _Serial = TestSupport::Serial::Fn();

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let Temp = Temp_Root("scenario-outcomes");

	let _Cache = TestSupport::Environment::Cache::Fn(&Temp, true);

	let Root = &Temp;

	TestSupport::Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/Watch.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"watch-scenario\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	let Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/Watch.toml",
	);

	let ID = Path.to_str().expect("scenario path").to_string();

	let First = LibraryMaintain::Build::Watch::Scenario_Outcomes::Fn(
		Root,
		&[ID.clone()],
		false,
	);

	assert_eq!(First.len(), 1);

	assert_eq!(First[0].Name, "Scenario:watch-scenario");

	assert!(First[0].Passed);

	assert_eq!(First[0].Detail, "ok");

	let Cached = LibraryMaintain::Build::Watch::Scenario_Outcomes::Fn(
		Root,
		&[ID.clone()],
		false,
	);

	assert_eq!(Cached.len(), 1);

	assert!(Cached[0].Passed);

	let Bypass =
		LibraryMaintain::Build::Watch::Scenario_Outcomes::Fn(Root, &[ID], true);

	assert_eq!(Bypass.len(), 1);

	assert!(Bypass[0].Passed);

	TestSupport::Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/WatchFail.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"watch-failing\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":2}]' }\n",
	);

	let Fail_Path = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/WatchFail.toml",
	);

	let Fail_ID =
		Fail_Path.to_str().expect("failing scenario path").to_string();

	let Failed = LibraryMaintain::Build::Watch::Scenario_Outcomes::Fn(
		Root,
		&[Fail_ID],
		false,
	);

	assert_eq!(Failed.len(), 1);

	assert_eq!(Failed[0].Name, "Scenario:watch-failing");

	assert!(!Failed[0].Passed);

	assert!(Failed[0].Detail.contains("scenario watch-failing failed"));

	let Entries = Hosted::Stage::Cache::Manager_Of(Root).Entries();

	assert!(Entries.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:watch-scenario"
	}));

	assert!(!Entries.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:watch-failing"
	}));

	LibraryMaintain::Validate::Incremental::Reset_Prune_State();

	let _ = std::fs::remove_dir_all(&Temp);
}

use crate::Support::Temp_Root::Fn as Temp_Root;
