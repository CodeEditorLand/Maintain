//! # Test::TestImpact::Metrics::Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification: Impact run with records test telemetry and metrics verification.

/// Impact run with records test telemetry and metrics verification.
#[test]
fn Impact_Run_With_Records_Test_Telemetry_And_Metrics_Verification() {
	let _Serial = Serial::Fn();

	let Temp = Temp("telemetry");

	Write_Manifests(&Temp);

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Maintain/Test/Validate.rs",
		"// fixture\n",
	);

	Scratch::Write::Fn(&Temp.Root, "Element/Common/tsconfig.json", "{}\n");

	Scratch::Write::Fn(
		&Temp.Root,
		"Element/Common/Source/Clock.ts",
		"export const clock = 1;\n",
	);

	let _Cache = Environment::Cache::Fn(&Temp.Root, true);

	let _Capture = Capture::Guard::Install();

	Capture::Clear::Fn();

	let Root = &Temp.Root;

	let Suite = TypeScript_Suite(
		"ts:Element/Common/Source/Clock.ts",
		"Element/Common/Source/Clock.ts",
	);

	let Plan = Plan {
		Mode: Mode::Selected,

		Changed: vec![Suite.Path.clone()],

		Unmapped: Vec::new(),

		Suites: vec![Suite.clone()],

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	let Failed = Impact::Run_With(Root, &Plan, false, false, |_| {
		Err(String::from("boom"))
	});

	assert!(Failed.is_err());

	let Records = Capture::All::Fn();

	let Failed_Row = Records
		.iter()
		.find(|Each| {
			Each.Stage == "Maintain.Test"
				&& Each.Owner.ends_with("/Test/Impact.rs")
		})
		.expect("failed telemetry");

	assert!(!Failed_Row.Success);

	assert!(!Impact::Cached(Root, &Suite, false));

	Capture::Clear::Fn();

	let Passed = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("passing run");

	assert_eq!(
		Passed,
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 }
	);

	let Hit = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("cached run");

	assert_eq!(Hit, Summary { Selected: 1, Passed: 0, Cached: 1, Failed: 0 });

	let Records = Capture::All::Fn();

	let Impact_Rows: Vec<&Hosted::Stage::Record> = Records
		.iter()
		.filter(|Each| {
			Each.Stage == "Maintain.Test"
				&& Each.Owner.ends_with("/Test/Impact.rs")
		})
		.collect();

	assert_eq!(Impact_Rows.len(), 2);

	assert!(Impact_Rows.iter().any(|Each| {
		Each.Cache == Hosted::Stage::Cache_Status::Miss && Each.Success
	}));

	assert!(Impact_Rows.iter().any(|Each| {
		Each.Cache == Hosted::Stage::Cache_Status::Hit && Each.Success
	}));

	let Test_Selection =
		LibraryMaintain::Performance::Metrics::Selection::Test::Struct::From_Plan(&Plan)
			.With_Summary(&Passed);

	let Sample = LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
		Stages: Records.clone(),

		Test: Some(Test_Selection),

		Outcomes: Incremental::Outcomes(Root),

		Parallel_Lanes: Some(2),

		..Default::default()
	};

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(&Sample);

	let Verification = Report.Verification.as_ref().expect("verification row");

	assert_eq!(Verification.Test_Runs, 2);

	assert_eq!(Verification.Test_Hits, 1);

	assert_eq!(Verification.Test_Misses, 1);

	assert_eq!(Verification.Test_Failed, 0);

	assert_eq!(Verification.Outcomes_Test, 1);

	assert_eq!(Verification.Parallel_Lanes, 2);

	let Test = Verification.Test.as_ref().expect("test selection");

	assert_eq!(Test.Mode, "selected");

	assert_eq!(Test.Selected_Suites, 1);

	assert_eq!(Test.Executed, 1);

	assert_eq!(Test.Passed, 1);

	assert_eq!(Test.Cached, 0);

	assert_eq!(Test.Failed, 0);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"test.miss-count"
		),
		Some(1)
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"test.executed-count"
		),
		Some(1)
	);

	let Empty = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default(),
	);

	assert_eq!(
		LibraryMaintain::Performance::Metrics::Budget::Value::Fn(
			&Empty,
			"test.miss-count"
		),
		None
	);
}

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite, Summary};
use LibraryMaintain::Validate::Incremental;

use TestSupport::{Environment, Scratch, Serial, Stage::Capture};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
use crate::Support::Write_Manifests::Fn as Write_Manifests;
