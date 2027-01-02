//! # Performance::Metrics::Budget::Test::Verdict::Evaluate_JSON_And_JSONL_Project_Closure_Prune_Verdicts_Deterministically: Evaluate JSON and JSONL project closure and prune verdicts deterministically.

/// Evaluate JSON and JSONL project closure and prune verdicts deterministically.
#[test]
fn Evaluate_JSON_And_JSONL_Project_Closure_Prune_Verdicts_Deterministically()
 {
	let Baseline = Build(&Sample {
		Stages: vec![Gate(100, Hosted::Stage::Cache_Status::Miss)],

		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Evicted: 10,

			Hits: 3,

			Misses: 1,

			..Default::default()
		}),

		Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
			Selected_Total: 4,

			Impact: Some(crate::Performance::Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(2),

				Total: Common::Notice::ContainerCount::New(5),

				..Default::default()
			}),

			..Default::default()
		}),

		Verification_Prune: Some(
			crate::Validate::Incremental::Prune_Report {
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

	let Measured = Build(&Sample {
		Stages: vec![Gate(200, Hosted::Stage::Cache_Status::Miss)],

		Cache: Some(Hosted::Cache::Metrics::Snapshot {
			Evicted: 10,

			Hits: 3,

			Misses: 1,

			..Default::default()
		}),

		Selection: Some(crate::Performance::Metrics::Selection::Counts::Struct {
			Selected_Total: 4,

			Impact: Some(crate::Performance::Metrics::Selection::Impact::Struct {
				Mode: String::from("selected"),

				Owners: Common::Notice::ContainerCount::New(1),

				Producers: Common::Notice::ContainerCount::New(4),

				Total: Common::Notice::ContainerCount::New(5),

				..Default::default()
			}),

			..Default::default()
		}),

		Verification_Prune: Some(
			crate::Validate::Incremental::Prune_Report {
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

	let Results = Evaluate(&Measured, &Baseline);

	let Json = Evaluate_JSON(&Measured, &Baseline);

	assert_eq!(Json, Evaluate_JSON(&Measured, &Baseline));

	assert_eq!(Json["schema"], Verdicts_Schema);

	assert_eq!(Json["schema"], "Land.PerformanceBudgetVerdicts/1");

	let Rows_JSON = Json["rows"].as_array().expect("rows array");

	assert_eq!(Rows_JSON.len(), Rows().len());

	assert_eq!(Results.len(), Rows().len());

	for (Index, Row) in Rows().iter().enumerate() {
		assert_eq!(Rows_JSON[Index]["id"], Row.ID);

		assert_eq!(Rows_JSON[Index]["unit"], Row.Unit);

		assert_eq!(Rows_JSON[Index]["id"], Results[Index].ID.as_str());

		assert_eq!(Rows_JSON[Index]["unit"], Results[Index].Unit.as_str());
	}

	let Impact = Row_Of(Rows_JSON, "selection.impact-producers");

	assert_eq!(Impact["baseline"], 2);

	assert_eq!(Impact["measured"], 4);

	assert_eq!(Impact["evaluation"]["verdict"], "regressed");

	assert_eq!(Impact["evaluation"]["ratio_basis_points"], 20000);

	assert_eq!(Impact["evaluation"]["delta_basis_points"], 10000);

	assert_eq!(Impact["evaluation"]["tolerance_basis_points"], 2000);

	assert_eq!(Impact["evaluation"]["baseline_samples"], 1);

	assert_eq!(Impact["evaluation"]["measured_samples"], 1);

	let Prune = Row_Of(Rows_JSON, "verification.prune-pruned");

	assert_eq!(Prune["baseline"], 2);

	assert_eq!(Prune["measured"], 4);

	assert_eq!(Prune["evaluation"]["verdict"], "regressed");

	assert_eq!(Prune["evaluation"]["tolerance_basis_points"], 1500);

	let Healed = Row_Of(Rows_JSON, "verification.prune-corrupt");

	assert_eq!(Healed["evaluation"]["verdict"], "within");

	let Reclaimed = Row_Of(Rows_JSON, "verification.prune-reclaimed-bytes");

	assert_eq!(Reclaimed["baseline"], 100);

	assert_eq!(Reclaimed["measured"], 50);

	assert_eq!(Reclaimed["evaluation"]["verdict"], "improved");

	let Invalidated = Row_Of(Rows_JSON, "verification.invalidated");

	assert_eq!(Invalidated["baseline"], 1);

	assert_eq!(Invalidated["measured"], 2);

	assert_eq!(Invalidated["evaluation"]["verdict"], "regressed");

	let Stage = Row_Of(Rows_JSON, "stage.rebuild-wall-millis");

	assert_eq!(Stage["baseline"], 100);

	assert_eq!(Stage["measured"], 200);

	assert_eq!(Stage["evaluation"]["verdict"], "regressed");

	let Evicted = Row_Of(Rows_JSON, "cache.evicted");

	assert_eq!(Evicted["evaluation"]["verdict"], "within");

	let Missing = Row_Of(Rows_JSON, "fact.index-misses");

	assert!(Missing["baseline"].is_null());

	assert!(Missing["measured"].is_null());

	assert!(Missing["evaluation"].is_null());

	let Evaluated =
		Results.iter().filter(|Each| Each.Evaluation.is_some()).count()
			as u64;

	let Comparable = Results
		.iter()
		.filter(|Each| {
			Each.Evaluation.as_ref().is_some_and(|Evaluation| {
				Evaluation.Verdict
					!= Hosted::Stage::Budget::Verdict::Incomparable
			})
		})
		.count() as u64;

	assert_eq!(Json["summary"]["rows"], Rows().len() as u64);

	assert_eq!(Json["summary"]["evaluated"], Evaluated);

	assert_eq!(Json["summary"]["comparable"], Comparable);

	assert_eq!(
		Json["summary"]["incomparable"],
		Rows().len() as u64 - Comparable
	);

	assert_eq!(Json["summary"]["regressed"], 4);

	assert_eq!(Json["summary"]["improved"], 1);

	assert!(Json["summary"]["within"].as_u64().unwrap_or(0) >= 2);

	assert_eq!(
		Json["summary"]["comparable"].as_u64().unwrap_or(0),
		Json["summary"]["improved"].as_u64().unwrap_or(0)
			+ Json["summary"]["within"].as_u64().unwrap_or(0)
			+ Json["summary"]["regressed"].as_u64().unwrap_or(0)
	);

	let Lines = Evaluate_JSONL(&Measured, &Baseline);

	assert_eq!(Lines, Evaluate_JSONL(&Measured, &Baseline));

	assert!(Lines.ends_with('\n'));

	let Parsed: Vec<serde_json::Value> = Lines
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("budget jsonl line"))
		.collect();

	assert_eq!(Parsed.len(), Rows().len());

	for (Index, Row) in Rows().iter().enumerate() {
		assert_eq!(Parsed[Index]["kind"], "budget");

		assert_eq!(Parsed[Index]["id"], Row.ID);

		assert_eq!(Parsed[Index]["unit"], Row.Unit);

		assert_eq!(Parsed[Index]["baseline"], Rows_JSON[Index]["baseline"]);

		assert_eq!(Parsed[Index]["measured"], Rows_JSON[Index]["measured"]);

		assert_eq!(
			Parsed[Index]["evaluation"],
			Rows_JSON[Index]["evaluation"]
		);
	}

	assert!(
		Check(&Measured, &Baseline)
			.unwrap_err()
			.contains("selection.impact-producers")
	);
}

use crate::Performance::Metrics::Budget::Check::Fn as Check;
use crate::Performance::Metrics::Budget::Evaluate::Fn as Evaluate;
use crate::Performance::Metrics::Budget::Evaluate_JSON::Fn as Evaluate_JSON;
use crate::Performance::Metrics::Budget::Evaluate_JSONL::Fn as Evaluate_JSONL;
use crate::Performance::Metrics::Budget::Rows::Fn as Rows;
use crate::Performance::Metrics::Budget::Verdicts_Schema::Const as Verdicts_Schema;
use crate::Performance::Metrics::Budget::Test::Gate::Fn as Gate;
use crate::Performance::Metrics::Budget::Test::Row_Of::Fn as Row_Of;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
