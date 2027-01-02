//! # Scenario::Assertion::Evaluate_Outcome: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Evaluate_Outcome` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Evaluates one assertion list into a full outcome document.
pub fn Fn(
	Actual: &Value,

	Assertions: &[Assertion],

	Scenario_ID: &str,

	Step_ID: &str,

	Observation: Option<&str>,
) -> Outcome {
	let Results = Evaluate(Actual, Assertions);

	let Total = Results.len();

	let Passed = Results.iter().filter(|Item| Item.Pass).count();

	let Failed = Total - Passed;

	Outcome {
		Schema: String::from(OUTCOME_SCHEMA),

		Scenario_ID: Scenario_ID.to_string(),

		Step_ID: Step_ID.to_string(),

		Observation: Observation.map(str::to_string),

		Generated_At: super::Report::Timestamp(),

		Results,

		Summary: Outcome_Summary { Total, Passed, Failed },

		Verdict: String::from(if Failed == 0 { "PASS" } else { "FAIL" }),
	}
}


use serde_json::Value;

use super::Evaluate::Fn as Evaluate;
use super::Outcome_Schema::Const as OUTCOME_SCHEMA;
use super::Outcome_Summary::Struct as Outcome_Summary;
use super::Outcome::Struct as Outcome;
use super::Rule::Enum as Assertion;
