//! # Test::TestImpact::Prune::Maintenance::Prune_Maintenance_Keeps_Active_Builtin_Scenario_Two_Output_Row: Prune maintenance keeps the active builtin scenario two-output row.

/// Prune maintenance keeps the active builtin scenario two-output row.
#[test]
fn Prune_Maintenance_Keeps_Active_Builtin_Scenario_Two_Output_Row() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("builtin-scenario-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Overrides = bbtree::unsync::BBTreeMap::new();

	let Result = ::Scenario::Runner::Entry::Run::Fn(
		Root,
		"runner-selftest",
		false,
		&Overrides,
	)
	.expect("runner-selftest runs");

	assert_eq!(Result.Report.Verdict, ::Scenario::Report::Verdict::Pass);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Removed_First = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Test"),
		"Maintain.Test",
		"scenario:retired-manifest-id",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("removed scenario identity");

	assert!(Incremental::Record(
		Root,
		&Removed_First,
		"Maintain.Test",
		"scenario:retired-manifest-id",
	));

	let Pruned = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Pruned.Failed, 0);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Outcomes = Incremental::Outcomes(Root);

	assert!(
		Outcomes.iter().any(|Each| { Each.Name == "scenario:runner-selftest" })
	);

	assert!(
		!Outcomes
			.iter()
			.any(|Each| { Each.Name == "scenario:retired-manifest-id" })
	);

	let Removed_Identity = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Test"),
		"Maintain.Test",
		"scenario:retired-manifest-id",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("removed scenario identity");

	assert!(Incremental::Record(
		Root,
		&Removed_Identity,
		"Maintain.Test",
		"scenario:retired-manifest-id",
	));

	let Except_Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,
		Incremental::Generic_Prune_Excluded_Namespaces,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Except_Report.Failed, 0);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Outcomes_After = Incremental::Outcomes(Root);

	assert!(
		Outcomes_After
			.iter()
			.any(|Each| { Each.Name == "scenario:runner-selftest" })
	);

	assert!(
		!Outcomes_After
			.iter()
			.any(|Each| { Each.Name == "scenario:retired-manifest-id" })
	);

	let Generic_Report =
		Incremental::Prune(Root, "", None, Incremental::Maximum_Entries);

	assert_eq!(Generic_Report.Failed, 0);

	assert_eq!(Generic_Report.Corrupt, 0);

	assert!(
		Generic_Report.Namespaces.iter().any(|Each| {
			Each.Namespace == "maintain-test" && Each.Kept >= 1
		})
	);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:runner-selftest"
	}));

	let Final_Outcomes = Incremental::Outcomes(Root);

	assert!(
		Final_Outcomes
			.iter()
			.any(|Each| { Each.Name == "scenario:runner-selftest" })
	);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Validate::Incremental;
use TestSupport::{Environment, Serial};

use crate::Support::Temp::Fn as Temp;
