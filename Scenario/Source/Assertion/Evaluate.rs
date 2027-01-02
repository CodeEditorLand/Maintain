//! # Scenario::Assertion::Evaluate: one public assertion leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Assertion::Evaluate` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Scenario::Assertion` router; verdict behavior is unchanged.

/// Evaluates every assertion and returns one evidence row each.
pub fn Fn(Actual: &Value, Assertions: &[Assertion]) -> Vec<Evidence> {
	let mut Results: Vec<Evidence> = Vec::new();

	for (Index, Rule) in Assertions.iter().enumerate() {
		let ID = Rule
			.Identifier()
			.map(str::to_string)
			.unwrap_or_else(|| format!("assertions[{Index}]"));

		let (Expected, Observed, Pass, Message) = Evaluate_Rule(Actual, Rule);

		Results.push(Evidence {
			ID,

			Kind: Rule.Kind().to_string(),

			Path: Rule.Path().map(str::to_string),

			Expected,

			Actual: Observed,

			Pass,

			Message,
		});
	}

	Results
}


use serde_json::Value;

use super::Evaluate_Rule::Fn as Evaluate_Rule;
use super::Evidence::Struct as Evidence;
use super::Rule::Enum as Assertion;
