//! # Performance::Metrics::Budget::Test::Value::Test_And_Verification_Budgets_Are_Relative_And_Incomparable_Without_Telemetry: Test and verification budgets are relative and incomparable without telemetry.

/// Test and verification budgets are relative and incomparable without telemetry.
#[test]
fn Test_And_Verification_Budgets_Are_Relative_And_Incomparable_Without_Telemetry()
 {
	let Empty = Build(&Sample::default());

	for ID in [
		"test.miss-count",
		"test.uncached-count",
		"test.failed-reruns",
		"test.rebuild-wall-millis",
		"test.executed-count",
		"shard.failed-count",
	] {
		assert_eq!(Value(&Empty, ID), None, "{ID}");
	}

	let Row_Of = |Stage: &str,

	              Owner: &str,

	              Cache: Hosted::Stage::Cache_Status,

	              Why: Hosted::Stage::Why_Rebuilt,

	              Wall: u64| {
		Hosted::Stage::Record {
			Stage: Stage.to_string(),

			Owner: Owner.to_string(),

			Timestamp_Millis: 0,

			Wall_Millis: Wall,

			CPU_Millis: None,

			Peak_Memory_Bytes: None,

			Input_Digest: None,

			Output_Digest: None,

			Cache,

			Why_Rebuilt: Why,

			Changed: false,

			Success: true,
		}
	};

	let Report = Build(&Sample {
		Stages: vec![
			Row_Of(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Impact.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				20,
			),
			Row_Of(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Shard.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				30,
			),
		],

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
			Executed: 2,

			..Default::default()
		}),

		..Default::default()
	});

	assert_eq!(Value(&Report, "test.miss-count"), Some(1));

	assert_eq!(Value(&Report, "test.uncached-count"), Some(1));

	assert_eq!(Value(&Report, "test.failed-reruns"), Some(0));

	assert_eq!(Value(&Report, "test.rebuild-wall-millis"), Some(50));

	assert_eq!(Value(&Report, "test.executed-count"), Some(2));

	assert_eq!(Value(&Report, "shard.failed-count"), Some(0));

	let Baseline = Build(&Sample {
		Stages: vec![
			Row_Of(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Impact.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				10,
			),
			Row_Of(
				"Maintain.Test",
				"Element/Maintain/Configuration/Source/Test/Shard.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				10,
			),
		],

		Test: Some(crate::Performance::Metrics::Selection::Test::Struct {
			Executed: 1,

			..Default::default()
		}),

		..Default::default()
	});

	let Results = Evaluate(&Report, &Baseline);

	let Row = Results
		.iter()
		.find(|Each| Each.ID == "test.rebuild-wall-millis")
		.expect("row");

	assert_eq!(Row.Baseline, Some(20));

	assert_eq!(Row.Measured, Some(50));

	assert!(
		Row.Evaluation
			.as_ref()
			.is_some_and(Hosted::Stage::Budget::Evaluation::Is_Regression)
	);
}

use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Value::Fn as Value;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
