//! # KnowledgeDce::Report: the machine-readable `--json` report
//!
//! ## Contract
//!
//! - `Fn(RunResult, Freshness, Check) -> Value`: the report shape `{ok, mode,
//!   fresh, problems, invariants, stages, counts, written, artifacts}` with
//!   `mode` `"check"` or `"generate"`.
//! - `written` is `{}` under `--Check` and otherwise names each artifact's
//!   write-if-changed flag; `artifacts` names the repo-relative paths.
//!
//! ## Limits
//!
//! - Keys are sorted (deterministic JSON); the JavaScript machine emitted the
//!   same report with insertion-ordered keys. JSON consumers see the same
//!   fields and values.

use serde_json::Value;

use super::{
	Check::Freshness,
	Contract::{ArtifactDirectory, RouteDispatchGenerated},
	JSON::Object,
	Run::RunOutcome,
};

/// Build the machine-readable report.
pub fn Fn(RunResult:&RunOutcome, Freshness:&Freshness, Check:bool) -> Value {
	let Failed = RunResult.Invariants.iter().any(|Each| !Each.Ok);

	let Passed = !Failed && Freshness.Fresh;

	let Written = match Check {
		true => Object(Vec::new()),

		false => {
			Object(vec![
				("Plan", Value::Bool(RunResult.Written.Plan)),
				("Certificate", Value::Bool(RunResult.Written.Certificate)),
				("State", Value::Bool(RunResult.Written.State)),
				("RouteDispatch", Value::Bool(RunResult.Written.RouteDispatch)),
			])
		},
	};

	let Artifacts = Object(vec![
		("Plan", Value::String(format!("{ArtifactDirectory}/Plan.json"))),
		(
			"Certificate",
			Value::String(format!("{ArtifactDirectory}/Certificate.json")),
		),
		("State", Value::String(format!("{ArtifactDirectory}/State.json"))),
		("RouteDispatch", Value::String(RouteDispatchGenerated.to_string())),
	]);

	Object(vec![
		("ok", Value::Bool(Passed)),
		(
			"mode",
			Value::String(
				match Check {
					true => "check",

					false => "generate",
				}
				.to_string(),
			),
		),
		("fresh", Value::Bool(Freshness.Fresh)),
		(
			"problems",
			Value::Array(
				Freshness
					.Problems
					.iter()
					.map(|Each| Value::String(Each.clone()))
					.collect(),
			),
		),
		(
			"invariants",
			Value::Array(
				RunResult.Invariants.iter().map(|Each| Each.JSON()).collect(),
			),
		),
		(
			"stages",
			Value::Array(
				RunResult.Stages.iter().map(|Each| Each.JSON()).collect(),
			),
		),
		(
			"counts",
			RunResult
				.Certificate
				.get("Metadata")
				.and_then(|Each| Each.get("Counts"))
				.cloned()
				.unwrap_or(Value::Null),
		),
		("written", Written),
		("artifacts", Artifacts),
	])
}
