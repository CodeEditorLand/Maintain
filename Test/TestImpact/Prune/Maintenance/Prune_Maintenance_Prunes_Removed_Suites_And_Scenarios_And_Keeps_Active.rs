//! # Test::TestImpact::Prune::Maintenance::Prune_Maintenance_Prunes_Removed_Suites_And_Scenarios_And_Keeps_Active: Prune maintenance prunes removed suites and scenarios and keeps active ones.

/// Prune maintenance prunes removed suites and scenarios and keeps active ones.
#[test]
fn Prune_Maintenance_Prunes_Removed_Suites_And_Scenarios_And_Keeps_Active() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("maintenance-test-pass");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	Hosted::Stage::Reset();

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let A = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",
		"Element/Common/Source/A.ts",
	);

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",
		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/C.ts",
		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &A, false));

	assert!(Impact::Record(Root, &C, false));

	let Active_Scenario = format!(
		"scenario:{}",
		::Scenario::Builtin::Identifiers()
			.into_iter()
			.next()
			.expect("builtin scenario identifier")
	);

	assert!(Record("Maintain.Test", &Active_Scenario));

	assert!(Record("Maintain.Test", "scenario:retired-manifest-id"));

	assert!(Record("Maintain.Validate", "Validator_A"));

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(
		Report.Namespaces.iter().all(|Each| Each.Namespace == "maintain-test")
	);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Pruned >= 2 && Each.Kept >= 2
	}));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == A.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == Active_Scenario
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	assert_eq!(Incremental::Last_Prune().expect("last prune snapshot"), Report);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact;
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
