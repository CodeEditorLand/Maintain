//! # Performance::Metrics::Test::Build::Build_Projects_Package_Copy_Stage_Reuse_Why_And_Budgets: Build projects package copy/stage reuse, why rows and budget values.

/// Build projects package copy/stage reuse, why rows and budget values.
#[test]
fn Build_Projects_Package_Copy_Stage_Reuse_Why_And_Budgets() {
	let Row = crate::Performance::Metrics::Package::Row {
		Copy_Hits: 1,

		Copy_Misses: 1,

		Stage_Hits: 1,

		Stage_Misses: 1,

		Reused: 3,

		Copied: 2,

		Removed: 1,

		Reused_Bytes: 30,

		Copied_Bytes: 20,

		Copy_Wall_Millis: 5,

		Copy_Wall_Millis_Max: 4,

		Stage_Wall_Millis: 9,

		Stage_Wall_Millis_Max: 7,

		Copy_Changed: 1,

		Stage_Changed: 1,

		Copy_Why: vec![crate::Performance::Metrics::Why_Row::Why_Row {
			Reason: String::from("cold"),

			Count: 1,
		}],

		Stage_Why: vec![crate::Performance::Metrics::Why_Row::Why_Row {
			Reason: String::from("input-changed"),

			Count: 1,
		}],
		..Default::default()
	};

	let Report =
		Build(&Sample { Package: Some(Row.clone()), ..Default::default() });

	assert_eq!(Report.Package, Some(Row));

	let JSONL = Render_JSONL(&Report);

	assert!(JSONL.lines().any(|Each| Each.contains("\"kind\":\"package\"")));

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"package.copy-misses"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"package.stage-misses"
		),
		Some(1)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"package.copied-files"
		),
		Some(2)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"package.copied-bytes"
		),
		Some(20)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"package.copy-wall-millis"
		),
		Some(5)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"package.stage-wall-millis"
		),
		Some(9)
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Report,
			"reuse.package-misses"
		),
		Some(2)
	);

	// Trace-only reports fold Maintain.Package* stage rows when no
	// collector row was supplied, and never double-count when the collector
	// row exists.
	let Folded = Build(&Sample {
		Stages: vec![
			Record(
				"Maintain.Package.Copy",
				"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				3,
			),
			Record(
				"Maintain.Package",
				"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Cold,
				7,
			),
		],
		..Default::default()
	});

	let Package = Folded.Package.as_ref().expect("folded package row");

	assert_eq!(Package.Copy_Hits, 1);

	assert_eq!(Package.Stage_Misses, 1);

	assert_eq!(Package.Copy_Wall_Millis, 3);

	assert_eq!(Package.Stage_Wall_Millis, 7);

	assert_eq!(Package.Stage_Wall_Millis_Max, 7);

	assert!(Package.Copy_Why.iter().any(|Each| Each.Reason == "current"));

	assert!(Package.Stage_Why.iter().any(|Each| Each.Reason == "cold"));

	let With_Row = Build(&Sample {
		Stages: vec![Record(
			"Maintain.Package.Copy",
			"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Input_Changed,
			11,
		)],
		Package: Some(crate::Performance::Metrics::Package::Row {
			Copy_Hits: 1,
			..Default::default()
		}),
		..Default::default()
	});

	let Package = With_Row.Package.as_ref().expect("collector row");

	assert_eq!(Package.Copy_Hits, 1);

	assert_eq!(Package.Copy_Misses, 0);

	assert_eq!(Package.Copy_Wall_Millis, 0);

	let Empty = Build(&Sample::default());

	assert!(Empty.Package.is_none());

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Empty,
			"package.copy-misses"
		),
		None
	);

	assert_eq!(
		crate::Performance::Metrics::Budget::Value::Fn(
			&Empty,
			"reuse.package-misses"
		),
		None
	);
}

use crate::Performance::Metrics::{
	Build::Fn as Build,
	Render::JSONL::Fn as Render_JSONL,
	Sample::Input::Struct as Sample,
	Test::Record::Fn as Record,
};
