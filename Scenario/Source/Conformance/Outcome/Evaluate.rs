//! # Scenario::Conformance::Outcome::Evaluate: evaluate every invariant into one evidence row each

/// Evaluates every invariant into one evidence row each.
pub fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Invariants: &[Invariant],
) -> Vec<Evidence> {
	let mut Results: Vec<Evidence> = Vec::new();

	for (Index, Rule) in Invariants.iter().enumerate() {
		let ID = Rule
			.Identifier()
			.map(str::to_string)
			.unwrap_or_else(|| format!("invariants[{Index}]"));

		let (Expected, Actual, Pass, Message) =
			Evaluate_Rule(Observations, Rule);

		Results.push(Evidence {
			ID,

			Kind: Rule.Kind().to_string(),

			Path: None,

			Expected,

			Actual,

			Pass,

			Message,
		});
	}

	Results
}

use bbtree::unsync::BBTreeMap;
use serde_json::Value;

use crate::Assertion::Evidence::Struct as Evidence;
use crate::Conformance::Invariant::Enum as Invariant;
use crate::Conformance::Rule::Evaluate_Rule::Fn as Evaluate_Rule;
