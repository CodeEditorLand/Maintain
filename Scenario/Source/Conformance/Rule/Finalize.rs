//! # Scenario::Conformance::Rule::Finalize: finalize one rule evaluation result tuple

/// Finalize one rule evaluation result tuple.
pub(super) fn Fn(
	Expected: Value,

	Actual: Value,

	Problems: Vec<String>,
) -> (Value, Value, bool, String) {
	let Pass = Problems.is_empty();

	let Message = if Pass {
		String::from("invariant passed")
	} else {
		Problems.join("; ")
	};

	(Expected, Actual, Pass, Message)
}

use serde_json::Value;
