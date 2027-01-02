//! # Test::TestImpact::Bypass::Scope::Prune_And_Prune_Maintenance_Except_Are_NoOp_Under_Bypass_Scope: Prune and prune maintenance except are no-ops under bypass scope.

/// Prune and prune maintenance except are no-ops under bypass scope.
#[test]
fn Prune_And_Prune_Maintenance_Except_Are_NoOp_Under_Bypass_Scope() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("prune-bypass-scope");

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

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	assert!(Impact::Record(Root, &C, false));

	assert!(Record("Maintain.Test", "scenario:retired-manifest-id"));

	let B = TypeScript_Suite(
		"ts:Element/Common/Source/B.ts",
		"Element/Common/Source/B.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/B.ts",
		"export const b = 1;\n",
	);

	assert!(Impact::Record(Root, &B, false));

	assert!(Incremental::Invalidate(Root, "Maintain.Test", &B.Name) >= 1);

	assert!(Incremental::Last_Invalidated() >= 1);

	assert!(Impact::Cached(Root, &A, false));

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		"maintain-test",
		"Corrupt_Slot",
		"producer-corrupt",
		"source-corrupt",
	)
	.expect("corrupt key");

	assert!(
		Manager
			.Write(&Corrupt_Key, &serde_json::json!({"Schema":"corrupt"}))
			.is_ok()
	);

	std::fs::remove_file(Root.join("Element/Common/Source/C.ts"))
		.expect("remove suite C file");

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
				Root,
				Incremental::Generic_Prune_Excluded_Namespaces,
				LibraryMaintain::Test::Cache::Maximum_Entries,
			),
			Incremental::Prune_Report::default()
		);

		assert_eq!(
			LibraryMaintain::Test::Cache::Prune(
				Root,
				"Maintain.Test",
				None,
				LibraryMaintain::Test::Cache::Maximum_Entries,
			),
			Incremental::Prune_Report::default()
		);

		assert_eq!(
			LibraryMaintain::Test::Cache::Prune_Maintenance(
				Root,
				LibraryMaintain::Test::Cache::Maximum_Entries,
			),
			Incremental::Prune_Report::default()
		);

		assert_eq!(
			Incremental::Prune_Except(
				Root,
				Incremental::Generic_Prune_Excluded_Namespaces,
				None,
				Incremental::Maximum_Entries,
			),
			Incremental::Prune_Report::default()
		);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		1
	);

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Slot"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == A.Name
	}));

	let Report = LibraryMaintain::Test::Cache::Prune_Maintenance_Except(
		Root,
		Incremental::Generic_Prune_Excluded_Namespaces,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert!(Report.Invalidated >= 1);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Hosted::Stage::Read()
			.iter()
			.filter(|Each| Each.Stage == "Maintain.Verify.CachePrune")
			.count(),
		2
	);

	assert!(Report.Namespaces.iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Pruned >= 2
			&& Each.Corrupt >= 1
			&& Each.Kept >= 1
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == C.Name
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test"
			&& Each.Name == "scenario:retired-manifest-id"
	}));

	assert!(!Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == "Corrupt_Slot"
	}));

	assert!(Manager.Entries().iter().any(|Each| {
		Each.Namespace == "maintain-test" && Each.Name == A.Name
	}));

	assert_eq!(Incremental::Last_Prune().expect("prune snapshot"), Report);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact;
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
