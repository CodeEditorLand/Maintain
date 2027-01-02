//! # Test::TestImpact::Prune::Maintenance::Test_Cache_Maintain_Clears_Last_Prune_On_NoOp_Paths: Test cache maintain clears last prune on no-op paths.

/// Test cache maintain clears last prune on no-op paths.
#[test]
fn Test_Cache_Maintain_Clears_Last_Prune_On_NoOp_Paths() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("test-cache-maintain-clear");

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/A.ts",
		"Element/Common/Source/A.ts",
	);

	Scratch::Write::Fn(
		Root,
		"Element/Common/Source/A.ts",
		"export const a = 1;\n",
	);

	assert!(Impact::Record(Root, &Suite, false));

	let Changed =
		vec![String::from("Element/Maintain/Configuration/Source/Registry.rs")];

	let Full_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Full,

		Changed: Changed.clone(),

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Unchanged_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Selected_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Selected,

		Changed,

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Seed = |Label: &str| -> Incremental::Prune_Report {
		let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
			Root,
			LibraryMaintain::Test::Cache::Maximum_Entries,
		);

		assert_eq!(Incremental::Last_Prune().expect(Label), Seeded);

		Seeded
	};

	Seed("full seed");

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Full_Plan, false),
		Incremental::Prune_Report::default()
	);

	assert!(Incremental::Last_Prune().is_none());

	Seed("dry seed");

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, true),
		Incremental::Prune_Report::default()
	);

	assert!(Incremental::Last_Prune().is_none());

	Seed("unchanged seed");

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Unchanged_Plan, false),
		Incremental::Prune_Report::default()
	);

	assert!(Incremental::Last_Prune().is_none());

	let Deferred_Seeded = Seed("deferred seed");

	{
		let _Deferred =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),
			Incremental::Prune_Report::default()
		);
	}

	assert_eq!(
		Incremental::Last_Prune()
			.expect("deferred scope preserves caller snapshot"),
		Deferred_Seeded
	);

	Seed("bypass seed");

	let Throwaway = Incremental::Identity_From_Digests(
		&Incremental::Namespace_For_Stage("Maintain.Test"),
		"Maintain.Test",
		"ts:Element/Common/Source/Throwaway.ts",
		"input",
		"owner",
		"gen",
		"config",
	)
	.expect("throwaway identity");

	assert!(Incremental::Record(
		Root,
		&Throwaway,
		"Maintain.Test",
		"ts:Element/Common/Source/Throwaway.ts",
	));

	assert!(
		Incremental::Invalidate(
			Root,
			"Maintain.Test",
			"ts:Element/Common/Source/Throwaway.ts",
		) >= 1
	);

	assert!(Incremental::Last_Invalidated() >= 1);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),
			Incremental::Prune_Report::default()
		);
	}

	assert!(Incremental::Last_Prune().is_none());

	assert!(Incremental::Last_Invalidated() >= 1);

	assert!(Impact::Cached(Root, &Suite, false));

	let Maintained =
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false);

	assert_eq!(Maintained.Failed, 0);

	assert!(Maintained.Invalidated >= 2);

	assert_eq!(Incremental::Last_Invalidated(), 0);

	assert_eq!(
		Incremental::Last_Prune().expect("selected prune snapshot"),
		Maintained
	);

	assert!(!Impact::Cached(Root, &Suite, false));

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
