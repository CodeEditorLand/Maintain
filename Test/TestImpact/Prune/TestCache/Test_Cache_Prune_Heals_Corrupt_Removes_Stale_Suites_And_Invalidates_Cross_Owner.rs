//! # Test::TestImpact::Prune::TestCache::Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner: Test cache prune heals corrupt entries, removes stale suites and invalidates cross-owner.

/// Test cache prune heals corrupt entries, removes stale suites and invalidates cross-owner.
#[test]
fn Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner()
 {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("test-cache-prune");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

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

	let Report = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Report.Failed, 0);

	assert_eq!(Report.Corrupt, 1);

	assert!(Report.Pruned >= 1);

	assert!(Report.Kept >= 1);

	assert_eq!(
		Report
			.Namespaces
			.iter()
			.filter(|Each| Each.Namespace == "maintain-test")
			.count(),
		1
	);

	let Json = Report.To_JSON();

	assert_eq!(Json["schema"], "Land.VerificationCachePrune/1");

	assert_eq!(Json["corrupt"], 1);

	assert!(Impact::Cached(Root, &A, false));

	assert!(!Impact::Cached(Root, &C, false));

	assert!(
		LibraryMaintain::Test::Cache::Invalidate_Cross_Owner(
			Root,
			&[String::from(
				"Element/Maintain/Configuration/Source/Registry.rs"
			)],
		) >= 1
	);

	assert!(!Impact::Cached(Root, &A, false));

	assert_eq!(
		LibraryMaintain::Test::Cache::Invalidate_Cross_Owner(
			Root,
			&[String::from("Element/Common/Source/Other.ts")],
		),
		0
	);

	assert!(Impact::Record(Root, &A, false));

	let After = LibraryMaintain::Test::Cache::Prune(
		Root,
		"Maintain.Test",
		None,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert!(After.Invalidated >= 1);

	assert!(
		After
			.Namespaces
			.iter()
			.any(|Each| Each.Namespace == "maintain-test" && Each.Kept >= 1)
	);

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact;
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
