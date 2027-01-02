//! # Performance::Metrics::Test::Build::Build_Aggregates_Stage_Cache_Why_And_Fanout: Build aggregates stage cache decisions, why-rebuilt reasons and fanout rows.

/// Build aggregates stage cache decisions, why-rebuilt reasons and fanout rows.
#[test]
fn Build_Aggregates_Stage_Cache_Why_And_Fanout() {
	let Sample = Sample {
		Stages: vec![
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				5,
			),
			Record(
				"Maintain.Gate",
				"Element/Maintain/Configuration/Source/Gate.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				20,
			),
			Record(
				"Maintain.Documentation.Render",
				"Element/Maintain/Configuration/Source/Documentation/Render.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Cold,
				30,
			),
		],

		..Default::default()
	};

	let Report = Build(&Sample);

	assert_eq!(Report.Schema, Schema);

	assert_eq!(Report.Stages.len(), 2);

	let Gate = Report
		.Stages
		.iter()
		.find(|Each| Each.Stage == "Maintain.Gate")
		.expect("gate row");

	assert_eq!(Gate.Runs, 2);

	assert_eq!(Gate.Hits, 1);

	assert_eq!(Gate.Misses, 1);

	assert_eq!(Gate.Wall_Millis, 25);

	assert_eq!(Gate.Wall_Millis_Max, 20);

	assert_eq!(Gate.Hit_Wall_Millis, 5);

	assert_eq!(Gate.Rebuild_Wall_Millis, 20);

	assert_eq!(Gate.Why.len(), 2);

	assert_eq!(Report.Fanout.Stages, 2);

	assert_eq!(Report.Fanout.Owners, 2);

	assert_eq!(Report.Fanout.Runs, 3);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Report::Schema::Const as Schema;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
