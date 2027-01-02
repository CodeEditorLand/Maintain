//! # Test::TestImpact::Cache::Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests: Scenario cache outcomes integrate with the shared ledger, metrics and override digests.

/// Scenario cache outcomes integrate with the shared ledger, metrics and
/// override digests.
#[test]
fn Scenario_Cache_Outcomes_Integrate_With_Shared_Ledger_Metrics_And_Override_Digests()
 {
	let _Serial = Serial::Fn();

	let Temp = Temp("scenario-cache");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Scratch::Write::Fn(
		&Temp.Root,
		"CacheProbe.toml",
		"Schema = \"land.scenario-runner.scenario/1\"\nID = \"cache-probe\"\nTitle = \"Cache probe\"\nAdapter = \"selftest\"\n\n[[Steps]]\nID = \"equal\"\nAction = \"assert\"\nArguments = { actual = '{\"value\":1}', assertions = '[{\"kind\":\"equal\",\"path\":\"value\",\"expected\":1}]' }\n",
	);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/tsconfig.json",
		"{\"compilerOptions\":{}}\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Override.txt", "one\n");

	let Path = Root.join("CacheProbe.toml");

	let Path_Str = Path.to_str().expect("scenario path");

	let Overrides = bbtree::unsync::BBTreeMap::new();

	Hosted::Stage::Reset();

	let First =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("first scenario run");

	assert_eq!(First.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Second =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("second scenario run");

	assert_eq!(Second.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Report = LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
		Root, None, None, None,
	)
	.expect("emit verification metrics");

	let Verification = Report.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Scenario_Runs, 2);

	assert_eq!(Verification.Scenario_Hits, 1);

	assert_eq!(Verification.Scenario_Misses, 1);

	assert_eq!(Verification.Scenario_Uncached, 0);

	assert_eq!(Verification.Scenario_Failed, 0);

	assert_eq!(Verification.Outcomes_Scenario, 1);

	assert_eq!(Verification.Test_Runs, 0);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"scenario.miss-count"
		),
		Some(1)
	);

	let mut Keyed = bbtree::unsync::BBTreeMap::new();

	Keyed.insert(String::from("input"), String::from("Override.txt"));

	let Third =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Keyed)
			.expect("override scenario run");

	assert_eq!(Third.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Fourth =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Keyed)
			.expect("override scenario hit");

	assert_eq!(Fourth.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	Scratch::Write::Fn(&Temp.Root, "Override.txt", "two\n");

	let Fifth =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Keyed)
			.expect("override changed scenario run");

	assert_eq!(Fifth.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let After = LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
		Root, None, None, None,
	)
	.expect("emit metrics after override runs");

	let Verification = After.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Scenario_Runs, 5);

	assert_eq!(Verification.Scenario_Hits, 2);

	assert_eq!(Verification.Scenario_Misses, 3);

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Pruned.Failed, 0);

	assert!(
		Pruned.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-test" && Each.Pruned >= 1
		})
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "scenario:cache-probe"
	}));

	let Sixth =
		::Scenario::Runner::Entry::Run::Fn(Root, Path_Str, false, &Overrides)
			.expect("post-prune scenario run");

	assert_eq!(Sixth.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Rehydrated =
		LibraryMaintain::Performance::Metrics::Emit::Verification::Fn(
			Root, None, None, None,
		)
		.expect("emit metrics after post-prune re-record");

	let Verification =
		Rehydrated.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Scenario_Runs, 6);

	assert_eq!(Verification.Outcomes_Scenario, 1);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "scenario:cache-probe"
	}));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
