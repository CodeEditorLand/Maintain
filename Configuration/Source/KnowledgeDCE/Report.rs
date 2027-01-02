//! # KnowledgeDCE::Report: the machine-readable `--JSON` report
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
use ::Generator::KnowledgeDCE::{
	Contract::{ArtifactDirectory, RouteDispatchGenerated},
	JSON::Object,
};

use super::{Check::Freshness, Run::RunOutcome};

/// Build the machine-readable report.
pub fn Fn(RunResult: &RunOutcome, Freshness: &Freshness, Check: bool) -> Value {
	let Passed =
		!RunResult.Invariants.iter().any(|Each| !Each.Ok) && Freshness.Fresh;

	let Written = match Check {
		true => Object(Vec::new()),

		false => {
			Object(vec![
				("Certificate", Value::Bool(RunResult.Written.Certificate)),
				("RouteDispatch", Value::Bool(RunResult.Written.RouteDispatch)),
			])
		},
	};

	let Artifacts = Object(vec![
		(
			"Plan",
			Value::String(
				Common::Profile::Layout::Build::StoreFile::Derived_Selector(
					Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEPlan,
				),
			),
		),
		(
			"Certificate",
			Value::String(format!("{ArtifactDirectory}/Certificate.json")),
		),
		(
			"State",
			Value::String(
				Common::Profile::Layout::Build::StoreFile::Derived_Selector(
					Store::Derived::Kind::DerivedKindEnum::KnowledgeDCEState,
				),
			),
		),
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
