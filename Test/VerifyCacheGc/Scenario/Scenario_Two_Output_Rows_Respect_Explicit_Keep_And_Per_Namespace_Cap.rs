//! # Test::VerifyCacheGc::Scenario::Scenario_Two_Output_Rows_Respect_Explicit_Keep_And_Per_Namespace_Cap: two-output scenario rows respect the explicit keep set and per-namespace cap.

/// Two-output scenario rows respect the explicit keep set and per-namespace cap.
#[test]
fn Scenario_Two_Output_Rows_Respect_Explicit_Keep_And_Per_Namespace_Cap() {
	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-keep-cap");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Incremental::Reset_Prune_State();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Scenario = |ID: &str| {
		format!(
			"Schema = \"land.scenario-runner.scenario/1\"\nID = \"{ID}\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = {{ actual = '{{\"value\":1}}', assertions = '[{{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}}]' }}\n"
		)
	};

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",
		&Scenario("repo-scenario-a"),
	);

	Scratch::Write::Fn(
		Root,
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
		&Scenario("repo-scenario-b"),
	);

	let RepoA = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoA.toml",
	);

	let RepoB = Root.join(
		"Element/Maintain/Configuration/Source/Performance/Scenario/RepoB.toml",
	);

	let Run = |Path: &std::path::Path| {
		let Result = ::Scenario::Runner::Entry::Run::Fn(
			Root,
			Path.to_str().expect("scenario path"),
			false,
			&Overrides,
		)
		.expect("scenario run");

		assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);
	};

	Run(&RepoA);

	std::thread::sleep(Duration::from_millis(3));

	Run(&RepoB);

	let Keep = vec![String::from("scenario:repo-scenario-b")];

	let Report = Incremental::Prune(Root, "Maintain.Test", Some(&Keep), 64);

	assert_eq!(Report.Scanned, 2);

	assert_eq!(Report.Kept, 1);

	assert_eq!(Report.Pruned, 1);

	assert_eq!(Report.Corrupt, 0);

	assert_eq!(Report.Failed, 0);

	assert_eq!(
		Names(Root, "maintain-test"),
		vec![String::from("scenario:repo-scenario-b")]
	);

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		!Outcomes.iter().any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));

	let _ = Incremental::Invalidate_Stage(Root, "Maintain.Test");

	Run(&RepoA);

	std::thread::sleep(Duration::from_millis(3));

	Run(&RepoB);

	let Capped = LibraryMaintain::Test::Cache::Prune_Maintenance(Root, 1);

	assert_eq!(Capped.Scanned, 2);

	assert_eq!(Capped.Kept, 1);

	assert_eq!(Capped.Pruned, 1);

	assert_eq!(Capped.Corrupt, 0);

	assert_eq!(Capped.Failed, 0);

	assert!(Capped.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Kept == 1 && Each.Pruned == 1
	}));

	assert_eq!(
		Names(Root, "maintain-test"),
		vec![String::from("scenario:repo-scenario-b")]
	);

	let Capped_Outcomes = Incremental::Outcomes(Root);

	assert!(
		!Capped_Outcomes
			.iter()
			.any(|Each| Each.Name == "scenario:repo-scenario-a")
	);

	assert!(Capped_Outcomes.iter().any(|Each| {
		Each.Name == "scenario:repo-scenario-b" && Each.Passed
	}));
}

use std::time::Duration;

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Names::Fn as Names;
use crate::Support::Temp::Fn as Temp;
