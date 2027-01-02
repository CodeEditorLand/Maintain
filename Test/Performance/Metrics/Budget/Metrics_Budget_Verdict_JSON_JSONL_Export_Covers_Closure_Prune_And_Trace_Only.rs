//! # Test::Performance::Metrics::Budget::Metrics_Budget_Verdict_JSON_JSONL_Export_Covers_Closure_Prune_And_Trace_Only: budget verdict JSON and JSONL exports cover closure and prune rows and keep trace-only rows incomparable.

/// Budget verdict JSON and JSONL exports cover closure and prune rows and keep trace-only rows incomparable.
#[test]
fn Metrics_Budget_Verdict_JSON_JSONL_Export_Covers_Closure_Prune_And_Trace_Only()
 {
	use LibraryMaintain::Performance::Metrics;

	let Record = |Wall: u64| {
		Hosted::Stage::Record {
			Stage: String::from("Maintain.Gate"),

			Owner: String::from(
				"Element/Maintain/Configuration/Source/Gate.rs",
			),

			Timestamp_Millis: 0,

			Wall_Millis: Wall,

			CPU_Millis: None,

			Peak_Memory_Bytes: None,

			Input_Digest: None,

			Output_Digest: None,

			Cache: Hosted::Stage::Cache_Status::Miss,

			Why_Rebuilt: Hosted::Stage::Why_Rebuilt::Input_Changed,

			Changed: false,

			Success: true,
		}
	};

	let Baseline = Metrics::Build::Fn(&Metrics::Sample::Input::Struct {
		Stages: vec![Record(100)],

		Selection: Some(Metrics::Selection::Counts::Struct {
			Selected_Total: 4,

			Impact: Some(Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(2),

				Total: Common::Notice::ContainerCount::New(5),

				..Default::default()
			}),

			..Default::default()
		}),

		Verification_Prune: Some(
			LibraryMaintain::Validate::Incremental::Prune_Report {
				Scanned: 10,

				Kept: 6,

				Pruned: 2,

				Corrupt: 1,

				Failed: 0,

				Reclaimed_Bytes: 100,

				Invalidated: 1,

				..Default::default()
			},
		),

		..Default::default()
	});

	let Measured = Metrics::Build::Fn(&Metrics::Sample::Input::Struct {
		Stages: vec![Record(200)],

		Selection: Some(Metrics::Selection::Counts::Struct {
			Selected_Total: 4,

			Impact: Some(Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(4),

				Total: Common::Notice::ContainerCount::New(5),

				..Default::default()
			}),

			..Default::default()
		}),

		Verification_Prune: Some(
			LibraryMaintain::Validate::Incremental::Prune_Report {
				Scanned: 10,

				Kept: 5,

				Pruned: 4,

				Corrupt: 1,

				Failed: 0,

				Reclaimed_Bytes: 50,

				Invalidated: 2,

				..Default::default()
			},
		),

		..Default::default()
	});

	let Json = Metrics::Budget::Evaluate_JSON::Fn(&Measured, &Baseline);

	assert_eq!(Json, Metrics::Budget::Evaluate_JSON::Fn(&Measured, &Baseline));

	assert_eq!(Json["schema"], "Land.PerformanceBudgetVerdicts/1");

	let Rows = Json["rows"].as_array().expect("verdict rows");

	assert_eq!(Rows.len(), Metrics::Budget::Rows::Fn().len());

	let Evaluated = Metrics::Budget::Evaluate::Fn(&Measured, &Baseline);

	assert_eq!(Evaluated.len(), Rows.len());

	for (Index, Result_Row) in Evaluated.iter().enumerate() {
		assert_eq!(Rows[Index]["id"], Result_Row.ID.as_str());

		assert_eq!(Rows[Index]["unit"], Result_Row.Unit.as_str());

		assert_eq!(
			Rows[Index]["baseline"],
			Result_Row
				.Baseline
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		assert_eq!(
			Rows[Index]["measured"],
			Result_Row
				.Measured
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		match &Result_Row.Evaluation {
			Some(Evaluation) => {
				assert_eq!(
					Rows[Index]["evaluation"]["verdict"],
					Evaluation.Verdict.As_Str()
				);

				assert_eq!(
					Rows[Index]["evaluation"]["baseline"],
					Evaluation.Baseline
				);

				assert_eq!(
					Rows[Index]["evaluation"]["measured"],
					Evaluation.Measured
				);

				assert_eq!(
					Rows[Index]["evaluation"]["tolerance_basis_points"],
					Evaluation.Tolerance_Basis_Points as u64
				);

				assert_eq!(
					Rows[Index]["evaluation"]["ratio_basis_points"],
					Evaluation
						.Ratio_Basis_Points
						.map(|Each| serde_json::Value::from(Each))
						.unwrap_or(serde_json::Value::Null)
				);

				assert_eq!(
					Rows[Index]["evaluation"]["delta_basis_points"],
					Evaluation
						.Delta_Basis_Points
						.map(|Each| serde_json::Value::from(Each))
						.unwrap_or(serde_json::Value::Null)
				);

				assert_eq!(
					Rows[Index]["evaluation"]["baseline_samples"],
					Evaluation.Baseline_Samples as u64
				);

				assert_eq!(
					Rows[Index]["evaluation"]["measured_samples"],
					Evaluation.Measured_Samples as u64
				);
			},

			None => assert!(Rows[Index]["evaluation"].is_null()),
		}
	}

	assert_eq!(
		Budget_Row(Rows, "selection.impact-producers")["evaluation"]["verdict"],
		"regressed"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.prune-pruned")["evaluation"]["verdict"],
		"regressed"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.prune-corrupt")["evaluation"]["verdict"],
		"within"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.prune-reclaimed-bytes")["evaluation"]["verdict"],
		"improved"
	);

	assert_eq!(
		Budget_Row(Rows, "verification.invalidated")["evaluation"]["verdict"],
		"regressed"
	);

	assert_eq!(
		Budget_Row(Rows, "stage.rebuild-wall-millis")["evaluation"]["verdict"],
		"regressed"
	);

	assert!(Budget_Row(Rows, "fact.index-misses")["evaluation"].is_null());

	assert_eq!(
		Json["summary"]["rows"],
		Metrics::Budget::Rows::Fn().len() as u64
	);

	assert_eq!(Json["summary"]["regressed"], 4);

	assert_eq!(Json["summary"]["improved"], 1);

	assert_eq!(
		Json["summary"]["comparable"].as_u64().unwrap_or(0)
			+ Json["summary"]["incomparable"].as_u64().unwrap_or(0),
		Metrics::Budget::Rows::Fn().len() as u64
	);

	let Lines = Metrics::Budget::Evaluate_JSONL::Fn(&Measured, &Baseline);

	assert_eq!(
		Lines,
		Metrics::Budget::Evaluate_JSONL::Fn(&Measured, &Baseline)
	);

	let Parsed: Vec<serde_json::Value> = Lines
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("budget jsonl line"))
		.collect();

	assert_eq!(Parsed.len(), Metrics::Budget::Rows::Fn().len());

	assert!(Parsed.iter().all(|Each| Each["kind"] == "budget"));

	for (Index, Result_Row) in Evaluated.iter().enumerate() {
		assert_eq!(Parsed[Index]["id"], Result_Row.ID.as_str());

		assert_eq!(Parsed[Index]["unit"], Result_Row.Unit.as_str());

		assert_eq!(
			Parsed[Index]["baseline"],
			Result_Row
				.Baseline
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		assert_eq!(
			Parsed[Index]["measured"],
			Result_Row
				.Measured
				.map(|Each| serde_json::Value::from(Each))
				.unwrap_or(serde_json::Value::Null)
		);

		assert_eq!(Parsed[Index]["evaluation"], Rows[Index]["evaluation"]);
	}

	assert_eq!(Parsed[0]["id"], Metrics::Budget::Rows::Fn()[0].ID);

	assert!(Metrics::Budget::Check::Fn(&Measured, &Baseline).is_err());

	let Report_JSONL = Metrics::Render::JSONL::Fn(&Measured);

	assert!(
		!Report_JSONL.lines().any(|Each| Each.contains("\"kind\":\"budget\""))
	);

	let Trace = Metrics::Build::Fn(&Metrics::Sample::Input::Struct::default());

	let Trace_Json = Metrics::Budget::Evaluate_JSON::Fn(&Trace, &Trace);

	assert_eq!(Trace_Json, Metrics::Budget::Evaluate_JSON::Fn(&Trace, &Trace));

	let Trace_Rows = Trace_Json["rows"].as_array().expect("trace rows");

	assert_eq!(Trace_Rows.len(), Metrics::Budget::Rows::Fn().len());

	assert!(Trace_Rows.iter().all(|Each| {
		Each["baseline"].is_null()
			&& Each["measured"].is_null()
			&& Each["evaluation"].is_null()
	}));

	assert_eq!(Trace_Json["summary"]["evaluated"], 0);

	assert_eq!(Trace_Json["summary"]["comparable"], 0);

	assert_eq!(Trace_Json["summary"]["regressed"], 0);

	assert_eq!(
		Trace_Json["summary"]["incomparable"],
		Metrics::Budget::Rows::Fn().len() as u64
	);

	let Trace_Lines = Metrics::Budget::Evaluate_JSONL::Fn(&Trace, &Trace);

	assert_eq!(
		Trace_Lines,
		Metrics::Budget::Evaluate_JSONL::Fn(&Trace, &Trace)
	);

	let Trace_Parsed: Vec<serde_json::Value> = Trace_Lines
		.lines()
		.map(|Each| {
			serde_json::from_str(Each).expect("trace budget jsonl line")
		})
		.collect();

	assert_eq!(Trace_Parsed.len(), Metrics::Budget::Rows::Fn().len());

	assert!(Trace_Parsed.iter().all(|Each| {
		Each["kind"] == "budget" && Each["evaluation"].is_null()
	}));

	assert!(Metrics::Budget::Check::Fn(&Trace, &Trace).is_ok());
}

use crate::Support::Budget_Row::Fn as Budget_Row;
