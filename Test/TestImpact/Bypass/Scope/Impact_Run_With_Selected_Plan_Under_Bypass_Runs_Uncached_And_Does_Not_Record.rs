//! # Test::TestImpact::Bypass::Scope::Impact_Run_With_Selected_Plan_Under_Bypass_Runs_Uncached_And_Does_Not_Record: Impact run with a selected plan under bypass runs uncached and does not record.

/// Impact run with a selected plan under bypass runs uncached and does not record.
#[test]
fn Impact_Run_With_Selected_Plan_Under_Bypass_Runs_Uncached_And_Does_Not_Record()
 {
	let _Serial = Serial::Fn();

	Incremental::Reset_Prune_State();

	let Temp = Temp("impact-bypass-run-with");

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

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Calls = AtomicUsize::new(0);

	{
		let _Bypass = Incremental::Bypass_Scope::Enter();

		let Summary = LibraryMaintain::Test::Impact::Run_With(
			Root,
			&Plan,
			false,
			false,
			|Each| {
				assert_eq!(Each.Name, Suite.Name);

				Calls.fetch_add(1, Ordering::Relaxed);

				Ok(())
			},
		)
		.expect("bypass run");

		assert_eq!(Summary.Selected, 1);

		assert_eq!(Summary.Passed, 1);

		assert_eq!(Summary.Cached, 0);
	}

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	assert!(Impact::Cached(Root, &Suite, false));

	let Cached_Summary = LibraryMaintain::Test::Impact::Run_With(
		Root,
		&Plan,
		false,
		false,
		|_| Err(String::from("cached pass must not execute the suite")),
	)
	.expect("cached run");

	assert_eq!(Cached_Summary.Selected, 1);

	assert_eq!(Cached_Summary.Cached, 1);

	assert_eq!(Cached_Summary.Failed, 0);

	assert_eq!(Calls.load(Ordering::Relaxed), 1);

	Incremental::Reset_Prune_State();
}

use std::sync::atomic::{AtomicUsize, Ordering};

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite, Summary};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
