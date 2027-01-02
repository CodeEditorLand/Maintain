//! # Test::TestImpact::Metrics::Emit_Metrics_Persists_Verification_Report_Outcomes_And_JSONL: Emit metrics persists the verification report, outcomes and JSONL.

/// Emit metrics persists the verification report, outcomes and JSONL.
#[test]
fn Emit_Metrics_Persists_Verification_Report_Outcomes_And_JSONL() {
	let _Serial = Serial::Fn();

	let Temp = Temp("emit-metrics");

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

	// A failed suite records failure telemetry, never caches and persists a
	// failed summary without any recorded test pass outcome.
	Hosted::Stage::Reset();

	let Failed = Impact::Run_With(Root, &Plan, false, false, |_| {
		Err(String::from("boom"))
	});

	assert!(Failed.is_err());

	let Failed_Summary =
		Summary { Selected: 1, Passed: 0, Cached: 0, Failed: 1 };

	Impact::Emit_Metrics(Root, None, &Plan, &Failed_Summary, false, None)
		.expect("persist failed metrics");

	let Failed_Report =
		LibraryMaintain::Performance::Metrics::Store::Report::Read(Root)
			.expect("read failed report")
			.expect("stored failed report");

	let Verification =
		Failed_Report.Verification.as_ref().expect("failed verification row");

	assert_eq!(Verification.Test_Runs, 1);

	assert_eq!(Verification.Test_Failed, 1);

	assert_eq!(Verification.Outcomes_Test, 0);

	let Test = Verification.Test.as_ref().expect("failed test selection");

	assert_eq!(Test.Executed, 1);

	assert_eq!(Test.Failed, 1);

	assert_eq!(Test.Passed, 0);

	assert_eq!(Test.Cached, 0);

	// A passing run and a cached hit persist hit/miss counts, the recorded
	// shared-ledger outcome, the parallel lane bound and JSONL kinds.
	Hosted::Stage::Reset();

	let Passed = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("passing run");

	let Hit = Impact::Run_With(Root, &Plan, false, false, |_| Ok(()))
		.expect("cached run");

	assert_eq!(Hit, Summary { Selected: 1, Passed: 0, Cached: 1, Failed: 0 });

	Impact::Emit_Metrics(Root, None, &Plan, &Passed, false, Some(2))
		.expect("persist passing metrics");

	let Report = LibraryMaintain::Performance::Metrics::Store::Report::Read(Root)
		.expect("read report")
		.expect("stored report");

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

	assert!(!Test.Release);

	let Lines = LibraryMaintain::Performance::Metrics::Render::JSONL::Fn(&Report);

	assert!(
		Lines.lines().any(|Each| Each.contains("\"kind\":\"verification\""))
	);

	assert!(Lines.lines().any(|Each| Each.contains("\"kind\":\"test\"")));

	// Release runs persist the release/full flags and cached-zero summary.
	let Release_Summary =
		Summary { Selected: 1, Passed: 1, Cached: 0, Failed: 0 };

	Impact::Emit_Metrics(Root, None, &Plan, &Release_Summary, true, None)
		.expect("persist release metrics");

	let Release_Report =
		LibraryMaintain::Performance::Metrics::Store::Report::Read(Root)
			.expect("read release report")
			.expect("stored release report");

	let Test = Release_Report
		.Verification
		.as_ref()
		.expect("release verification")
		.Test
		.as_ref()
		.expect("release test selection");

	assert!(Test.Release);

	assert!(Test.Full);

	assert_eq!(Test.Cached, 0);

	// An unchanged plan persists nothing and leaves the stored report intact.
	let Unchanged = Plan {
		Mode: Mode::Unchanged,

		Changed: Vec::new(),

		Unmapped: Vec::new(),

		Suites: Vec::new(),

		Notes: Vec::new(),

		Impact: Default::default(),
	};

	Impact::Emit_Metrics(
		Root,
		None,
		&Unchanged,
		&Summary::default(),
		false,
		None,
	)
	.expect("unchanged metrics no-op");

	let Still = LibraryMaintain::Performance::Metrics::Store::Report::Read(Root)
		.expect("read stored report")
		.expect("stored report preserved");

	assert!(
		Still
			.Verification
			.as_ref()
			.expect("preserved verification")
			.Test
			.as_ref()
			.expect("preserved test selection")
			.Release
	);
}

use LibraryMaintain::Test::Impact::{self, Mode, Plan, Suite, Summary};

use TestSupport::{Environment, Scratch, Serial};

use crate::Support::Temp::Fn as Temp;
use crate::Support::TypeScript_Suite::Fn as TypeScript_Suite;
use crate::Support::Write_Manifests::Fn as Write_Manifests;
