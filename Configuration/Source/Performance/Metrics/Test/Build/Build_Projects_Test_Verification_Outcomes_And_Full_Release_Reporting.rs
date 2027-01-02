//! # Performance::Metrics::Test::Build::Build_Projects_Test_Verification_Outcomes_And_Full_Release_Reporting: Build projects test verification outcomes and full/release reporting.

/// Build projects test verification outcomes and full/release reporting.
#[test]
fn Build_Projects_Test_Verification_Outcomes_And_Full_Release_Reporting() {
	let mut Failed = Record(
		"Maintain.Test",
		"Element/Maintain/Configuration/Source/Test/Shard.rs",
		Hosted::Stage::Cache_Status::Uncached,
		Hosted::Stage::Why_Rebuilt::Always_Run,
		30,
	);

	Failed.Success = false;

	let Sample = Sample {
		Stages: vec![
			Record(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Impact.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				5,
			),
			Record(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Impact.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				20,
			),
			Failed,
			Record(
				"Maintain.Validate",
				"Element/Maintain/Configuration/Source/Validate.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				1,
			),
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Cold,
				2,
			),
		],

		Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
			Mode: String::from("selected"),

			Selected_Total: 3,

			..Default::default()
		}),

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
			Mode: String::from("selected"),

			Selected_Suites: 3,

			Rust_Suites: 1,

			Vitest_Suites: 1,

			TypeScript_Suites: 1,

			Executed: 2,

			Passed: 1,

			Cached: 1,

			Failed: 1,

			..Default::default()
		}),

		Parallel_Lanes: Some(2),

		..Default::default()
	};

	let Report = Build(&Sample);

	let Verification = Report.Verification.as_ref().expect("verification");

	assert_eq!(Verification.Test_Runs, 3);

	assert_eq!(Verification.Test_Hits, 1);

	assert_eq!(Verification.Test_Misses, 1);

	assert_eq!(Verification.Test_Uncached, 1);

	assert_eq!(Verification.Test_Failed, 1);

	assert_eq!(Verification.Test_Wall_Millis, 55);

	assert_eq!(Verification.Test_Hit_Wall_Millis, 5);

	assert_eq!(Verification.Test_Rebuild_Wall_Millis, 50);

	assert_eq!(Verification.Shard_Runs, 1);

	assert_eq!(Verification.Shard_Failed, 1);

	assert_eq!(Verification.Shard_Wall_Millis, 30);

	assert_eq!(Verification.Parallel_Lanes, 2);

	let Selection = Report.Selection.as_ref().expect("selection");

	assert_eq!(Selection.Outcome_Runs, 5);

	assert_eq!(Selection.Outcome_Hits, 2);

	assert_eq!(Selection.Outcome_Executed, 3);

	let Lines = Render_JSONL(&Report);

	assert!(
		Lines
			.lines()
			.any(|Each| Each.contains("\"kind\":\"verification\""))
	);

	assert!(Lines.lines().any(|Each| Each.contains("\"kind\":\"test\"")));

	let Full = Build(&Sample {
		Stages: vec![
			Record(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Impact.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				10,
			),
			Record(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Shard.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				12,
			),
		],

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
			Mode: String::from("full"),

			Full: true,

			Release: true,

			Selected_Suites: 2,

			Executed: 2,

			Passed: 2,

			Cached: 0,

			Failed: 0,

			..Default::default()
		}),

		..Default::default()
	});

	let Verification =
		Full.Verification.as_ref().expect("full verification");

	assert_eq!(Verification.Test_Hits, 0);

	assert_eq!(Verification.Test_Uncached, 2);

	assert_eq!(Verification.Test_Rebuild_Wall_Millis, 22);

	let Test = Verification.Test.as_ref().expect("full test selection");

	assert!(Test.Full);

	assert!(Test.Release);

	assert_eq!(Test.Cached, 0);

	assert_eq!(Test.Executed, 2);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
use crate::Performance::Metrics::Test::Record::Fn as Record;
