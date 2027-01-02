//! # Test::TestImpact::Prune::TestCache::Test_Cache_Prune_Except_Applies_Suite_Predicate_And_Excluded_Namespace: Test cache prune except applies the suite predicate and excluded namespace.

/// Test cache prune except applies the suite predicate and excluded namespace.
#[test]
fn Test_Cache_Prune_Except_Applies_Suite_Predicate_And_Excluded_Namespace() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("prune-except-suite");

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

	assert!(Record("Maintain.Validate", "Validator_A"));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Gate_Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-gate",
		"Corrupt_Gate_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("gate corrupt key");

	assert!(
		Manager
			.Write(&Gate_Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	let Report = LibraryMaintain::Test::Cache::Prune_Except(
		Root,
		Incremental::Gate_Owned_Namespaces,
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Pruned >= 1 && Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Kept >= 1
	}));

	assert!(Report.Namespaces.iter().all(|Each| {
		Each.Namespace != "maintain-gate"
			&& Each.Namespace != "maintain-typescript-validity"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:custom-file-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-validate" && Each.Name == "Validator_A"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-gate" && Each.Name == "Corrupt_Gate_Slot"
	}));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact;
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
