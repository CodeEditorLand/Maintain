//! # Scenario::Conformance::Rule::Workbench::Evaluate_Dom_IDs: evaluate the dom-ids-unique invariant

/// Evaluate the dom-ids-unique invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({"ids": "unique and non-empty", "rootPresent": true});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Root = Bool_At(Observed, "rootPresent").unwrap_or(false);

	let IDs: Vec<String> = Array_At(Observed, "ids")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Duplicates = Duplicate_Values(&IDs);

	let mut Problems: Vec<String> = Vec::new();

	if !Root {
		Problems.push(String::from("workbench root missing"));
	}

	if IDs.is_empty() {
		Problems.push(String::from("no DOM ids observed"));
	}

	if !Duplicates.is_empty() {
		Problems.push(format!("duplicate DOM ids: {}", Duplicates.join(", ")));
	}

	Finalize(
		Expected,
		json!({
			"count": IDs.len(),
			"distinct": Distinct_Count(&IDs),
			"duplicates": Duplicates,
			"rootPresent": Root,
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Observe::JSON::Bool_At::Fn as Bool_At;
use crate::Conformance::Observe::Collection::Distinct_Count::Fn as Distinct_Count;
use crate::Conformance::Observe::Collection::Duplicate_Values::Fn as Duplicate_Values;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
