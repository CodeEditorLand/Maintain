//! # Performance::Metrics::Budget::Test::Verdict::Evaluate_JSON_Trace_Only_Rows_Stay_Incomparable_And_Deterministic: Evaluate JSON trace-only rows stay incomparable and deterministic.

/// Evaluate JSON trace-only rows stay incomparable and deterministic.
#[test]
fn Evaluate_JSON_Trace_Only_Rows_Stay_Incomparable_And_Deterministic() {
	let Trace = Build(&Sample::default());

	let Json = Evaluate_JSON(&Trace, &Trace);

	assert_eq!(Json, Evaluate_JSON(&Trace, &Trace));

	let Rows_JSON = Json["rows"].as_array().expect("rows array");

	assert_eq!(Rows_JSON.len(), Rows().len());

	for Each in Rows_JSON {
		assert!(Each["baseline"].is_null());

		assert!(Each["measured"].is_null());

		assert!(Each["evaluation"].is_null());
	}

	assert_eq!(Json["summary"]["rows"], Rows().len() as u64);

	assert_eq!(Json["summary"]["evaluated"], 0);

	assert_eq!(Json["summary"]["comparable"], 0);

	assert_eq!(Json["summary"]["regressed"], 0);

	assert_eq!(Json["summary"]["incomparable"], Rows().len() as u64);

	let Lines = Evaluate_JSONL(&Trace, &Trace);

	assert_eq!(Lines, Evaluate_JSONL(&Trace, &Trace));

	let Parsed: Vec<serde_json::Value> = Lines
		.lines()
		.map(|Each| serde_json::from_str(Each).expect("budget jsonl line"))
		.collect();

	assert_eq!(Parsed.len(), Rows().len());

	assert!(Parsed.iter().all(|Each| {
		Each["kind"] == "budget" && Each["evaluation"].is_null()
	}));

	assert!(Check(&Trace, &Trace).is_ok());
}

use crate::Performance::Metrics::Budget::Check::Fn as Check;
use crate::Performance::Metrics::Budget::Evaluate_JSON::Fn as Evaluate_JSON;
use crate::Performance::Metrics::Budget::Evaluate_JSONL::Fn as Evaluate_JSONL;
use crate::Performance::Metrics::Budget::Rows::Fn as Rows;
use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
