//! # Scenario::Conformance::Outcome::Evaluate_Outcome: evaluate one invariant list into a full outcome document

/// Evaluates one invariant list into a full outcome document.
pub fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Invariants: &[Invariant],

	Scenario_ID: &str,

	Step_ID: &str,
) -> Outcome {
	let Results = Evaluate(Observations, Invariants);

	let Total = Results.len();

	let Passed = Results.iter().filter(|Item| Item.Pass).count();

	let Failed = Total - Passed;

	Outcome {
		Schema: String::from(OUTCOME_SCHEMA),

		Scenario_ID: Scenario_ID.to_string(),

		Step_ID: Step_ID.to_string(),

		Observation: None,

		Generated_At: crate::Report::Timestamp(),

		Results,

		Summary: Outcome_Summary { Total, Passed, Failed },

		Verdict: String::from(if Failed == 0 { "PASS" } else { "FAIL" }),
	}
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::Assertion::Outcome::Struct as Outcome;
use crate::Assertion::Outcome_Summary::Struct as Outcome_Summary;
use crate::Assertion::Outcome_Schema::Const as OUTCOME_SCHEMA;
use crate::Conformance::Invariant::Enum as Invariant;
use crate::Conformance::Outcome::Evaluate::Fn as Evaluate;
