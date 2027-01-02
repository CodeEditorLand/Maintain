//! # Test::TestImpact::Prune::TestCache::Test_Cache_Prune_Preserves_AdHoc_Scenario_Rows: Test cache prune preserves ad-hoc scenario rows.

/// Test cache prune preserves ad-hoc scenario rows.
#[test]
fn Test_Cache_Prune_Preserves_AdHoc_Scenario_Rows() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("prune-adhoc-scenario");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Record = |Stage: &str, Name: &str| -> bool {
		let Namespace = Incremental::Namespace_For_Stage(Stage);

		let Identity = Incremental::Identity_From_Digests(
			&Namespace, Stage, Name, "input", "owner", "gen", "config",
		)
		.expect("identity");

		Incremental::Record(Root, &Identity, Stage, Name)
	};

	let C = TypeScript_Suite(
		"ts:Element/Common/Source/C.ts",
		"Element/Common/Source/C.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/C.ts",
		"export const c = 1;\n",
	);

	assert!(Impact::Record(Root, &C, false));

	assert!(Record("Maintain.Test", "scenario:custom-file-id"));

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:custom-file-id"
	}));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact;
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
