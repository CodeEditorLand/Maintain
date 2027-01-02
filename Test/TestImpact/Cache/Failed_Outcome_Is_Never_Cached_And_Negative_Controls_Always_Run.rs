//! # Test::TestImpact::Cache::Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run: A failed outcome is never cached and negative controls always run.

/// A failed outcome is never cached and negative controls always run.
#[test]
fn Failed_Outcome_Is_Never_Cached_And_Negative_Controls_Always_Run() {
	let _Serial = Serial::Fn();

	let Temp = Temp("failed");

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Selected = Plan {
		Mode: Mode::Selected,

		Changed: vec![Suite.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),
		Impact: Default::default(),
	};

	let Calls = std::cell::Cell::new(0usize);

	let Failed = Impact::Run_With(
		Root,
		&Selected,
		false,
		false,
		|_| -> Result<(), String> {
			Calls.set(Calls.get() + 1);

			Err(String::from("boom"))
		},
	);

	assert_eq!(Failed.expect_err("failed run"), "boom");

	assert_eq!(Calls.get(), 1);

	assert!(!Impact::Cached(Root, &Suite, false));

	let Passed = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("passing run");

	assert_eq!(
		Passed,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	assert_eq!(Calls.get(), 2);

	assert!(Impact::Cached(Root, &Suite, false));

	let Reused = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("cached run");

	assert_eq!(
		Reused,
		Summary { Selected: 1, Passed: 0, Cached: 1, Failed: 0 }
	);

	assert_eq!(Calls.get(), 2);

	// An input change invalidates the cached pass and reruns the suite.
	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 3;\n",
	);

	let Again = Impact::Run_With(Root, &Selected, false, false, |_| {
		Calls.set(Calls.get() + 1);

		Ok(())
	})
	.expect("invalidated run");

	assert_eq!(Again, Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 });

	assert_eq!(Calls.get(), 3);

	// Negative controls always run, even when a pass marker exists.
	let Control = Suite {
		Name: String::from("ts-negative"),

		Negative_Controls: true,

		..Suite.clone()
	};

	assert!(Impact::Record(Root, &Control, false));

	assert!(Impact::Cached(Root, &Control, false));

	let Control_Plan = Plan {
		Mode: Mode::Selected,

		Changed: vec![Control.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Control.clone()],

		Notes: Vec::new(),
		Impact: Default::default(),
	};

	let Control_Run =
		Impact::Run_With(Root, &Control_Plan, false, false, |_| {
			Calls.set(Calls.get() + 1);

			Ok(())
		})
		.expect("negative control run");

	assert_eq!(
		Control_Run,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	assert_eq!(Calls.get(), 4);

	// An uncacheable (missing input) suite always runs and is never recorded.
	let Missing = TypeScript_Suite(
		"ts:Element/Common/Source/Missing.ts",
		"Element/Common/Source/Missing.ts",
	);

	assert!(!Impact::Cached(Root, &Missing, false));

	assert!(!Impact::Record(Root, &Missing, false));

	let Missing_Plan = Plan {
		Mode: Mode::Selected,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: vec![Missing],

		Notes: Vec::new(),
		Impact: Default::default(),
	};

	let Missing_Run =
		Impact::Run_With(Root, &Missing_Plan, false, false, |_| {
			Calls.set(Calls.get() + 1);

			Ok(())
		})
		.expect("uncacheable run");

	assert_eq!(
		Missing_Run,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	assert_eq!(Calls.get(), 5);
}

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite, Summary};

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
