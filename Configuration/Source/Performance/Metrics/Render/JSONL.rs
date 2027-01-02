//! # Performance::Metrics::Render::JSONL: one canonical JSON object per metric row in deterministic order
//!
//! ## Contract
//!
//! - `Fn(&Report::Row::Struct) -> String`: one canonical JSON object per metric row in deterministic order, with additive per-sub-row kinds appended after the existing lines.
//!
//! ## Limits
//!
//! - One leaf of `Performance::Metrics`; the parent module owns the shared contract.

/// One canonical JSON object per metric row in deterministic order. Existing
/// parent rows keep their keys/order; additive per-sub-row kinds
/// (`cache-shard`, `documentation-why`, `package-why` with `phase`,
/// `test-why`, `outcome-stage`, `shard-root`, `certificate-row`,
/// `pipeline-savings`, `pipeline-impact`, `pipeline-verification-prune`,
/// `pipeline-shard-provenance`, `pipeline-certificate-outcomes`,
/// `verification-prune-namespace`, `pipeline-verification-prune-namespace`,
/// `pipeline-shard-root`, `pipeline-shard-outcome`,
/// `pipeline-certificate-outcome`, `pipeline-certificate-cache`,
/// `pipeline-certificate-cache-row`, `pipeline-certificate-collector` and
/// `pipeline-certificate-collector-row`) are appended after the existing
/// lines.
pub fn Fn(Report: &Report) -> String {
	let mut Lines: Vec<String> = Vec::new();

	for Stage in &Report.Stages {
		if let Ok(Value) = serde_json::to_value(Stage) {
			if let Some(Line) = JSONL_Line("stage", Value) {
				Lines.push(Line);
			}
		}

		for Why in &Stage.Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"owner":&Stage.Owner,
				"reason":&Why.Reason,
				"stage":&Stage.Stage,
			});

			if let Some(Line) = JSONL_Line("why", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Pipeline) = &Report.Pipeline {
		for Stage in &Pipeline.Stages {
			if let Ok(Value) = serde_json::to_value(Stage) {
				if let Some(Line) = JSONL_Line("pipeline-stage", Value) {
					Lines.push(Line);
				}
			}
		}
	}

	let Optional: Vec<(&str, Option<serde_json::Value>)> = vec![
		(
			"cache",
			Report
				.Cache
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"fact-scan",
			Report
				.Fact_Scan
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"side-pass",
			Report
				.Side_Pass
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"scan",
			Report
				.Scan
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"documentation",
			Report
				.Documentation
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"package",
			Report
				.Package
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"package-prune",
			Report
				.Package_Prune
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"selection",
			Report
				.Selection
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"verification",
			Report
				.Verification
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"verification-prune",
			Report
				.Verification_Prune
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"pipeline",
			Report
				.Pipeline
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		(
			"execution",
			Report
				.Execution
				.as_ref()
				.and_then(|Each| serde_json::to_value(Each).ok()),
		),
		("fanout", serde_json::to_value(&Report.Fanout).ok()),
	];

	for (Kind, Value) in Optional {
		if let Some(Value) = Value {
			if let Some(Line) = JSONL_Line(Kind, Value) {
				Lines.push(Line);
			}
		}
	}

	for Layout in &Report.Cache_Layout {
		if let Ok(Value) = serde_json::to_value(Layout) {
			if let Some(Line) = JSONL_Line("cache-layout", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Test) =
		Report.Verification.as_ref().and_then(|Each| Each.Test.as_ref())
	{
		if let Ok(Value) = serde_json::to_value(Test) {
			if let Some(Line) = JSONL_Line("test", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Verification) = Report.Verification.as_ref() {
		for Shard in &Verification.Shard_Provenance {
			if let Ok(Value) = serde_json::to_value(Shard) {
				if let Some(Line) = JSONL_Line("shard-provenance", Value) {
					Lines.push(Line);
				}
			}
		}

		for Outcome in &Verification.Certificate_Outcomes {
			if let Ok(Value) = serde_json::to_value(Outcome) {
				if let Some(Line) = JSONL_Line("certificate-outcome", Value) {
					Lines.push(Line);
				}
			}
		}

		if let Some(Certificate) = &Verification.Certificate {
			if let Ok(Value) = serde_json::to_value(Certificate) {
				if let Some(Line) = JSONL_Line("certificate", Value) {
					Lines.push(Line);
				}
			}
		}
	}

	if let Some(Cache) = Report.Cache.as_ref() {
		for Shard in &Cache.Shards {
			if let Ok(Value) = serde_json::to_value(Shard) {
				if let Some(Line) = JSONL_Line("cache-shard", Value) {
					Lines.push(Line);
				}
			}
		}
	}

	if let Some(Documentation) = Report.Documentation.as_ref() {
		for Why in &Documentation.Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("documentation-why", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Package) = Report.Package.as_ref() {
		for Why in &Package.Copy_Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"phase":"copy",
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("package-why", Value) {
				Lines.push(Line);
			}
		}

		for Why in &Package.Stage_Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"phase":"stage",
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("package-why", Value) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Verification) = Report.Verification.as_ref() {
		for Why in &Verification.Test_Why {
			let Value = serde_json::json!({
				"count":Why.Count,
				"reason":&Why.Reason,
			});

			if let Some(Line) = JSONL_Line("test-why", Value) {
				Lines.push(Line);
			}
		}

		for Stage in &Verification.Outcome_Stages {
			if let Ok(Value) = serde_json::to_value(Stage) {
				if let Some(Line) = JSONL_Line("outcome-stage", Value) {
					Lines.push(Line);
				}
			}
		}

		for Root in &Verification.Shard_Roots {
			if let Ok(Value) = serde_json::to_value(Root) {
				if let Some(Line) = JSONL_Line("shard-root", Value) {
					Lines.push(Line);
				}
			}
		}

		if let Some(Certificate) = &Verification.Certificate {
			for Row in &Certificate.Certificates {
				if let Ok(Value) = serde_json::to_value(Row) {
					if let Some(Line) = JSONL_Line("certificate-row", Value) {
						Lines.push(Line);
					}
				}
			}
		}
	}

	if let Some(Pipeline) = Report.Pipeline.as_ref() {
		if let Ok(Value) = serde_json::to_value(&Pipeline.Savings) {
			if let Some(Line) = JSONL_Line("pipeline-savings", Value) {
				Lines.push(Line);
			}
		}

		if let Some(Impact) = &Pipeline.Impact {
			if let Ok(Value) = serde_json::to_value(Impact) {
				if let Some(Line) = JSONL_Line("pipeline-impact", Value) {
					Lines.push(Line);
				}
			}
		}

		if let Some(Prune) = &Pipeline.Verification_Prune {
			if let Ok(Value) = serde_json::to_value(Prune) {
				if let Some(Line) =
					JSONL_Line("pipeline-verification-prune", Value)
				{
					Lines.push(Line);
				}
			}
		}

		if let Some(Shard) = &Pipeline.Shard_Provenance {
			if let Some(Line) = JSONL_Line(
				"pipeline-shard-provenance",
				serde_json::json!({ "shard_provenance": Shard }),
			) {
				Lines.push(Line);
			}
		}

		if let Some(Certificate) = &Pipeline.Certificate_Outcomes {
			if let Some(Line) = JSONL_Line(
				"pipeline-certificate-outcomes",
				serde_json::json!({ "certificate_outcomes": Certificate }),
			) {
				Lines.push(Line);
			}
		}
	}

	if let Some(Prune) = Report.Verification_Prune.as_ref() {
		for Namespace in &Prune.Namespaces {
			if let Ok(Value) = serde_json::to_value(Namespace) {
				if let Some(Line) =
					JSONL_Line("verification-prune-namespace", Value)
				{
					Lines.push(Line);
				}
			}
		}
	}

	if let Some(Pipeline) = Report.Pipeline.as_ref() {
		if let Some(Prune) = &Pipeline.Verification_Prune {
			for Namespace in &Prune.Namespaces {
				if let Ok(Value) = serde_json::to_value(Namespace) {
					if let Some(Line) = JSONL_Line(
						"pipeline-verification-prune-namespace",
						Value,
					) {
						Lines.push(Line);
					}
				}
			}
		}
	}

	if let Some(Pipeline) = Report.Pipeline.as_ref() {
		if let Some(Shard) = &Pipeline.Shard_Provenance {
			if let Some(Roots) = Shard["shards"].as_array() {
				for Each in Roots {
					if let Some(Line) =
						JSONL_Line("pipeline-shard-root", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}

			if let Some(Outcomes) = Shard["shard_outcomes"].as_array() {
				for Each in Outcomes {
					if let Some(Line) =
						JSONL_Line("pipeline-shard-outcome", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}

			if let Some(Outcomes) = Shard["certificate_outcomes"].as_array() {
				for Each in Outcomes {
					if let Some(Line) =
						JSONL_Line("pipeline-certificate-outcome", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}

			if let Some(Cache) = Shard["certificate_cache"].as_object() {
				if let Some(Line) = JSONL_Line(
					"pipeline-certificate-cache",
					serde_json::Value::Object(Cache.clone()),
				) {
					Lines.push(Line);
				}

				if let Some(Rows) =
					Cache.get("Certificates").and_then(|Each| Each.as_array())
				{
					for Each in Rows {
						if let Some(Line) = JSONL_Line(
							"pipeline-certificate-cache-row",
							Each.clone(),
						) {
							Lines.push(Line);
						}
					}
				}
			}
		}

		if let Some(Certificate) = &Pipeline.Certificate_Outcomes {
			if let Some(Collector) = Certificate["collector"].as_object() {
				if let Some(Line) = JSONL_Line(
					"pipeline-certificate-collector",
					serde_json::Value::Object(Collector.clone()),
				) {
					Lines.push(Line);
				}

				if let Some(Rows) = Collector
					.get("Certificates")
					.and_then(|Each| Each.as_array())
				{
					for Each in Rows {
						if let Some(Line) = JSONL_Line(
							"pipeline-certificate-collector-row",
							Each.clone(),
						) {
							Lines.push(Line);
						}
					}
				}
			}

			if let Some(Outcomes) = Certificate["outcomes"].as_array() {
				for Each in Outcomes {
					if let Some(Line) =
						JSONL_Line("pipeline-certificate-outcome", Each.clone())
					{
						Lines.push(Line);
					}
				}
			}
		}
	}

	if Lines.is_empty() {
		return String::new();
	}

	let mut Text = Lines.join("\n");

	Text.push('\n');

	Text
}

use crate::Performance::Metrics::Render::Line::Fn as JSONL_Line;
use crate::Performance::Metrics::Report::Row::Struct as Report;
