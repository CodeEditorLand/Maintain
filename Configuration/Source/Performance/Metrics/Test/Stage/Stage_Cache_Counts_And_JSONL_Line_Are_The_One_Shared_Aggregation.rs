//! # Performance::Metrics::Test::Stage::Stage_Cache_Counts_And_JSONL_Line_Are_The_One_Shared_Aggregation: Stage::Cache_Counts::Struct and Render::Line::Fn are the one shared aggregation.

/// Stage::Cache_Counts::Struct and Render::Line::Fn are the one shared aggregation.
#[test]
fn Stage_Cache_Counts_And_JSONL_Line_Are_The_One_Shared_Aggregation() {
	let Report = Build(&Sample {
		Stages: vec![
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				1,
			),
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Cold,
				1,
			),
		],

		..Default::default()
	});

	let Run = crate::Performance::Metrics::Savings::Run::Fn(&Report, "Maintain.Gate");

	assert_eq!(Run["runs"], 2);

	assert_eq!(Run["hits"], 1);

	assert_eq!(Run["misses"], 1);

	let mut Counts = crate::Performance::Metrics::Stage::Cache_Counts::Struct::default();

	Counts.Observe(Hosted::Stage::Cache_Status::Hit);

	Counts.Observe(Hosted::Stage::Cache_Status::Miss);

	Counts.Add_Row(&Report.Stages[0]);

	assert_eq!(Counts.Hits.Value(), 2);

	assert_eq!(Counts.Misses.Value(), 2);

	let Line = crate::Performance::Metrics::Render::Line::Fn("stage", serde_json::json!({"stage":"x"}))
		.expect("jsonl line");

	assert!(Line.contains("\"kind\":\"stage\""));

	assert!(Line.contains("\"stage\":\"x\""));
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
