//! # Performance::Metrics::Test::Pipeline::Pipeline_Report_Projects_Stage_Status_Cache_Why_And_Savings: Pipeline report projects stage status, cache, why and savings rows.

/// Pipeline report projects stage status, cache, why and savings rows.
#[test]
fn Pipeline_Report_Projects_Stage_Status_Cache_Why_And_Savings() {
	use crate::Build::Pipeline::{
		Report as Pipeline_Report,
		Selection as Pipeline_Selection,
		Stage as Pipeline_Stage,
		Stage_Outcome,
		Status as Pipeline_Status,
	};

	let Prune = crate::Validate::Incremental::Prune_Report {
		Scanned: 4,

		Kept: 3,

		Pruned: 1,

		..Default::default()
	};

	let mut Closure = crate::Validate::Impact::Closure::Empty(
		crate::Validate::Select::Mode::Full,
	);

	Closure.Stages.push(Pipeline_Stage::Gate.ID().to_string());

	Closure.Owners.push(String::from("Maintain"));

	let Shard = serde_json::json!({
		"root": "abc",

		"shards": [{"name": "Upstream"}]
	});

	let Certificate = serde_json::json!({"generators": 2});

	let Report = Pipeline_Report {
		Selection: Some(Pipeline_Selection::Regenerate),

		Passed: true,

		Bypass: true,

		Verification_Prune: Some(Prune.clone()),

		Impact: Some(Closure),

		Shard_Provenance: Some(Shard.clone()),

		Certificate_Outcomes: Some(Certificate.clone()),

		Stages: vec![
			Stage_Outcome {
				Stage: Pipeline_Stage::OrderCheck,

				ID: Pipeline_Stage::OrderCheck.ID().to_string(),

				Status: Pipeline_Status::Resumed,

				Cache: Some(Hosted::Stage::Cache_Status::Hit),

				Why: Some(Hosted::Stage::Why_Rebuilt::Current),

				Changed: false,

				Detail: String::from("checkpoint current"),
			},
			Stage_Outcome {
				Stage: Pipeline_Stage::Codegen,

				ID: Pipeline_Stage::Codegen.ID().to_string(),

				Status: Pipeline_Status::Ran,

				Cache: None,

				Why: None,

				Changed: true,

				Detail: String::from("codegen complete"),
			},
		],
	};

	let Row = crate::Performance::Metrics::Pipeline::Row::Struct::From_Report(&Report);

	assert_eq!(Row.Selection.as_deref(), Some("regenerate"));

	assert!(Row.Passed);

	assert!(Row.Bypass);

	assert_eq!(
		Row.Verification_Prune.as_ref().map(|Each| Each.Pruned),
		Some(1)
	);

	assert_eq!(
		Row.Impact.as_ref().map(|Each| Each.Mode.as_str()),
		Some("full")
	);

	assert_eq!(
		Row.Impact.as_ref().map(|Each| Each.Stages.Value()),
		Some(1)
	);

	assert_eq!(
		Row.Impact.as_ref().map(|Each| Each.Owners.Value()),
		Some(1)
	);

	assert_eq!(Row.Shard_Provenance.as_ref(), Some(&Shard));

	assert_eq!(Row.Certificate_Outcomes.as_ref(), Some(&Certificate));

	let Null = Pipeline_Report {
		Shard_Provenance: None,

		Certificate_Outcomes: None,

		..Report.clone()
	};

	let Null_Row = crate::Performance::Metrics::Pipeline::Row::Struct::From_Report(&Null);

	assert!(Null_Row.Shard_Provenance.is_none());

	assert!(Null_Row.Certificate_Outcomes.is_none());

	assert_eq!(Row.Savings.Stages, 2);

	assert_eq!(Row.Savings.Ran, 1);

	assert_eq!(Row.Savings.Resumed, 1);

	assert_eq!(Row.Savings.Failed, 0);

	assert_eq!(Row.Savings.Hits, 1);

	assert_eq!(Row.Stages.len(), 2);

	assert_eq!(Row.Stages[0].Stage, "order-check");

	assert_eq!(Row.Stages[0].Status, "resumed");

	assert_eq!(Row.Stages[0].Cache.as_deref(), Some("hit"));

	assert_eq!(Row.Stages[0].Why.as_deref(), Some("current"));

	assert_eq!(Row.Stages[0].Detail, "checkpoint current");

	assert_eq!(Row.Stages[1].Stage, "codegen");

	assert_eq!(Row.Stages[1].Status, "ran");

	let Savings = crate::Performance::Metrics::Stage::Outcome_Savings::Fn(&[
		crate::Performance::Metrics::Stage::Outcome_Row::Struct {
			Cache: Some(Hosted::Stage::Cache_Status::Hit),
			Ran: false,
			Resumed: true,
			Failed: false,
		},
		crate::Performance::Metrics::Stage::Outcome_Row::Struct {
			Cache: None,
			Ran: true,
			Resumed: false,
			Failed: false,
		},
	]);

	assert_eq!(Savings["stages"], 2);

	assert_eq!(Savings["resumed"], 1);

	assert_eq!(Savings["hits"], 1);

	assert_eq!(Savings["ran"], 1);

	assert_eq!(Report.Cache_Savings(), Savings);

	let Metrics = Build(&Sample {
		Pipeline: Some(Row.clone()),

		..Default::default()
	});

	assert_eq!(Metrics.Pipeline.as_ref(), Some(&Row));

	let Lines = Render_JSONL(&Metrics);

	assert!(
		Lines.lines().any(|Each| Each.contains("\"kind\":\"pipeline\""))
	);

	assert!(
		Lines
			.lines()
			.any(|Each| Each.contains("\"kind\":\"pipeline-stage\""))
	);

	assert!(
		Lines
			.lines()
			.any(|Each| Each.contains("\"Stage\":\"order-check\""))
	);

	assert!(Render_JSON(&Metrics).contains("\"Pipeline\""));

	assert!(Render_JSONL(&Metrics).lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")
			&& Each.contains("\"Bypass\":true")
	}));

	assert!(Render_JSONL(&Metrics).lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")
			&& Each.contains("\"Pruned\":1")
			&& Each.contains("\"Mode\":\"full\"")
	}));

	assert!(Render_JSONL(&Metrics).lines().any(|Each| {
		Each.contains("\"kind\":\"pipeline\"")
			&& Each.contains("\"Shard_Provenance\"")
			&& Each.contains("\"Certificate_Outcomes\"")
	}));
}

use crate::Performance::Metrics::Build::Fn as Build;
use crate::Performance::Metrics::Render::JSON::Fn as Render_JSON;
use crate::Performance::Metrics::Render::JSONL::Fn as Render_JSONL;
use crate::Performance::Metrics::Sample::Input::Struct as Sample;
use crate::Performance::Metrics::Selection::Counts::Struct as Selection;
