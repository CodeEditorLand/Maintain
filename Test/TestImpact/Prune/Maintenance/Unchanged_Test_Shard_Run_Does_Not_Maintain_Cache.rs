//! # Test::TestImpact::Prune::Maintenance::Unchanged_Test_Shard_Run_Does_Not_Maintain_Cache: An unchanged test shard run does not maintain the cache.

/// An unchanged test shard run does not maintain the cache.
#[test]
fn Unchanged_Test_Shard_Run_Does_Not_Maintain_Cache() {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("unchanged-shard-run");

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

	let Unchanged = LibraryMaintain::Test::Impact::Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Summary =
		LibraryMaintain::Test::Shard::Run(Root, &Unchanged, false, false)
			.expect("unchanged shard run");

	assert_eq!(Summary.Selected, 0);

	assert_eq!(Summary.Passed, 0);

	assert!(Impact::Cached(Root, &Suite, false));

	assert!(Incremental::Last_Prune().is_none());

	Incremental::Reset_Prune_State();
}

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite, Summary};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
