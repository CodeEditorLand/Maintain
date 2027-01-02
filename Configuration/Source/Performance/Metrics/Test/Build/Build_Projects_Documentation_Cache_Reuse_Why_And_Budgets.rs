//! # Performance::Metrics::Test::Build::Build_Projects_Documentation_Cache_Reuse_Why_And_Budgets: Build projects documentation cache reuse, why rows and budgets.

/// Build projects documentation cache reuse, why rows and budgets.
#[test]
fn Build_Projects_Documentation_Cache_Reuse_Why_And_Budgets() {
	let Sample = Sample {
		Stages: vec![
			Record(
				"Maintain.Documentation.Render.Alpha",
				"Element/Maintain/Configuration/Source/Documentation/Render.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				5,
			),
			Record(
				"Maintain.Documentation.Render.Beta",
				"Element/Maintain/Configuration/Source/Documentation/Render.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
				7,
			),
			Record(
				"Maintain.Documentation.Publish.Alpha",
				"Element/Maintain/Configuration/Source/Documentation/Publish/Verify.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				3,
			),
			Record(
				"Maintain.Documentation.Publish.Docs",
				"Element/Maintain/Configuration/Source/Template/Docs/Verify.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				2,
			),
			Record(
				"Maintain.Documentation.Gc",
				"Element/Maintain/Configuration/Source/Documentation/Render/Gc.rs",
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
				1,
			),
			Record(
				"Maintain.Documentation.Gc.Pruned",
				"Element/Maintain/Configuration/Source/Documentation/Render/Gc.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Output_Changed,
				1,
			),
			Record(
				"Maintain.Documentation.Publish.Gc.Pruned",
				"Element/Maintain/Configuration/Source/Documentation/Publish/Gc.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Output_Changed,
				1,
			),
		],

		Documentation: Some(::PerformanceDocumentation::Row {
			Template_Card_Hits: 3,
			Template_Card_Misses: 1,
			Manual_Page_Hits: 4,
			Manual_Page_Misses: 2,
			Coverage_Matrix_Fix_Hits: 1,
			Coverage_Matrix_Fix_Misses: 1,
			Reused_Cards: 3,
			Rendered_Cards: 1,
			Reused_Pages: 4,
			Rendered_Pages: 2,
			Why: vec![::PerformanceDocumentation::Why_Row {
				Reason: String::from("input-changed"),
				Count: 1,
			}],
			..Default::default()
		}),

		..Default::default()
	};

	let Report = Build(&Sample);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation row");

	assert_eq!(Documentation.Template_Card_Hits, 3);

	assert_eq!(Documentation.Template_Card_Misses, 1);

	assert_eq!(Documentation.Manual_Page_Hits, 4);

	assert_eq!(Documentation.Manual_Page_Misses, 2);

	assert_eq!(Documentation.Reused_Cards, 3);

	assert_eq!(Documentation.Rendered_Cards, 1);

	assert_eq!(Documentation.Reused_Pages, 4);

	assert_eq!(Documentation.Rendered_Pages, 2);

	assert_eq!(Documentation.Documentation_Hits, 1);

	assert_eq!(Documentation.Documentation_Misses, 1);

	assert_eq!(Documentation.Publish_Hits, 1);

	assert_eq!(Documentation.Publish_Verified, 2);

	assert_eq!(Documentation.Documentation_Gc_Runs, 1);

	assert_eq!(Documentation.Documentation_Gc_Pruned, 1);

	assert_eq!(Documentation.Publish_Gc_Pruned, 1);

	assert!(
		Documentation.Why.iter().any(|Each| {
			Each.Reason == "input-changed" && Each.Count == 1
		})
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"documentation.template-card-misses"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"documentation.manual-page-misses"
		),
		Some(2)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"documentation.coverage-matrix-misses"
		),
		Some(1)
	);

	let Lines = Render_JSONL(&Report);

	assert!(
		Lines
			.lines()
			.any(|Each| Each.contains("\"kind\":\"documentation\""))
	);

	let Empty = Build(&Sample::default());

	assert!(Empty.Documentation.is_none());

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Empty,
			"documentation.template-card-misses"
		),
		None
	);
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Test::Record::Fn as Record;
