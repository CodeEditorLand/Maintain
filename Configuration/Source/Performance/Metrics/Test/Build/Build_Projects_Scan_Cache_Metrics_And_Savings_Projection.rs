//! # Performance::Metrics::Test::Build::Build_Projects_Scan_Cache_Metrics_And_Savings_Projection: Build projects scan cache metrics and savings projections.

/// Build projects scan cache metrics and savings projections.
#[test]
fn Build_Projects_Scan_Cache_Metrics_And_Savings_Projection() {
	let Outcome =
		|Stage: &str, Cache: Hosted::Stage::Cache_Status, Passed: bool| {
			crate::Validate::Incremental::Outcome_Row {
				Stage: Stage.to_string(),

				Name: String::from("check"),

				Namespace: String::from("maintain-gate"),

				Generator: String::new(),

				Input_Digest: String::new(),

				Configuration_Digest: String::new(),

				Output_Digest: String::new(),

				Passed,

				Cache,

				Why: Hosted::Stage::Why_Rebuilt::Current,
			}
		};

	let Sample = Sample {
		Stages: vec![
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				7,
			),
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				11,
			),
		],

		Scan: Some(Hosted::Scan::Metrics::Snapshot {
			File_Hits: 2,
			File_Misses: 3,
			Parsed_Errors: 1,
			..Default::default()
		}),

		Outcomes: vec![
			Outcome(
				"Maintain.Gate",
				Hosted::Stage::Cache_Status::Hit,
				true,
			),
			Outcome(
				"Maintain.Gate",
				Hosted::Stage::Cache_Status::Miss,
				false,
			),
		],

		..Default::default()
	};

	let Report = Build(&Sample);

	let Scan = Report.Scan.as_ref().expect("scan row");

	assert_eq!(Scan.File_Misses, 3);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"scan.file-misses"
		),
		Some(3)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"scan.parsed-errors"
		),
		Some(1)
	);

	let Verification = Report.Verification.as_ref().expect("verification");

	assert_eq!(Verification.Outcomes_Hits, 1);

	assert_eq!(Verification.Outcomes_Misses, 1);

	assert_eq!(Verification.Outcomes_Passed, 1);

	assert_eq!(Verification.Outcomes_Failed, 1);

	assert_eq!(Verification.Outcome_Stages.len(), 1);

	let Cache = crate::Performance::Metrics::Savings::Cache::Fn(&Report);

	assert_eq!(Cache["hits"], 1);

	assert_eq!(Cache["misses"], 1);

	assert_eq!(Cache["reused"], 1);

	let Run = crate::Performance::Metrics::Savings::Run::Fn(&Report, "Maintain.Gate");

	assert_eq!(Run["runs"], 2);

	assert_eq!(Run["hits"], 1);

	assert_eq!(Run["rebuild_wall_millis"], 11);

	let Savings = crate::Performance::Metrics::Savings::JSON::Fn(&Report, None, "Maintain.Gate");

	assert_eq!(Savings["cache"]["total"], 2);

	assert!(
		crate::Performance::Metrics::Savings::Summary::Fn(&Report, None, "Maintain.Gate")
			.contains("selection=full")
	);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
