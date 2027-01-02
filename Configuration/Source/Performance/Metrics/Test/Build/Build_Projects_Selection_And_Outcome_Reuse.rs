//! # Performance::Metrics::Test::Build::Build_Projects_Selection_And_Outcome_Reuse: Build projects selection counts and outcome reuse rows.

/// Build projects selection counts and outcome reuse rows.
#[test]
fn Build_Projects_Selection_And_Outcome_Reuse() {
	let Sample = Sample {
		Stages: vec![
			Record(
				"Maintain.Validate",
				"Element/Maintain/Configuration/Source/Validate.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				1,
			),
			Record(
				"Maintain.Validate",
				"Element/Maintain/Configuration/Source/Validate.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				2,
			),
		],

		Selection: Some(Selection {
			Mode: String::from("selected"),

			Changed_Files: 2,

			Selected_Total: 7,

			..Default::default()
		}),

		..Default::default()
	};

	let Report = Build(&Sample);

	let Selection = Report.Selection.as_ref().expect("selection");

	assert_eq!(Selection.Outcome_Runs, 2);

	assert_eq!(Selection.Outcome_Hits, 1);

	assert_eq!(Selection.Outcome_Executed, 1);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
use crate::Performance::Metrics::Test::Record::Fn as Record;
