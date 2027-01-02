//! # Test::TestImpact::Prune::Maintenance::Test_Cache_Maintain_Skips_Full_DryRun_And_Deferred_Plans: Test cache maintain skips full, dry-run and deferred plans.

/// Test cache maintain skips full, dry-run and deferred plans.
#[test]
fn Test_Cache_Maintain_Skips_Full_DryRun_And_Deferred_Plans() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("test-cache-maintain-skip");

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

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Full_Plan, false),
		Incremental::Prune_Report::default()
	);

	assert!(Impact::Cached(Root, &Suite, false));

	let Unchanged_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Unchanged_Plan, false),
		Incremental::Prune_Report::default()
	);

	assert!(Impact::Cached(Root, &Suite, false));

	let Selected_Plan = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Selected,

		Changed,

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	assert_eq!(
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, true),
		Incremental::Prune_Report::default()
	);

	assert!(Impact::Cached(Root, &Suite, false));

	{
		let _Deferred =
			LibraryMaintain::Test::Cache::Defer_Maintenance_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),
			Incremental::Prune_Report::default()
		);
	}

	assert!(Impact::Cached(Root, &Suite, false));

	let Maintained =
		LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false);

	assert_eq!(Maintained.Failed, 0);

	assert!(!Impact::Cached(Root, &Suite, false));

	assert!(Impact::Record(Root, &Suite, false));

	let Seeded = LibraryMaintain::Test::Cache::Prune_Maintenance(
		Root,
		LibraryMaintain::Test::Cache::Maximum_Entries,
	);

	assert_eq!(Incremental::Last_Prune().expect("seeded prune"), Seeded);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		assert_eq!(
			LibraryMaintain::Test::Cache::Maintain(Root, &Selected_Plan, false),
			Incremental::Prune_Report::default()
		);
	}

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(Incremental::Last_Prune().is_none());

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
