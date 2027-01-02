//! # Scenario::Conformance::Rule::Notification::Evaluate_Toast_Once: evaluate the toast-once-per-request invariant

/// Evaluate the toast-once-per-request invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Message_Contains: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"ledgerCount": 1,
		"matchingToasts": 1,
		"messageContains": Message_Contains,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Toasts = Array_At(Observed, "toasts");

	let Matching = Toasts
		.iter()
		.filter(|Toast| Text_At(Toast, "text").contains(Message_Contains))
		.count();

	let Ledger = Ledger_Count(Observed.get("ledger"), None);

	let mut Problems: Vec<String> = Vec::new();

	if Matching != 1 {
		Problems.push(format!("matching toasts={Matching} (expected 1)"));
	}

	if Ledger != Some(1) {
		Problems.push(format!("ledger count={Ledger:?} (expected 1)"));
	}

	Finalize(
		Expected,
		json!({
			"ledgerCount": Ledger,
			"matchingToasts": Matching,
			"toastCount": Toasts.len(),
		}),
		Problems,
	)
}

use bbtree::unsync::BBTreeMap;
use serde_json::{Value, json};

use crate::Conformance::Observe::JSON::Array_At::Fn as Array_At;
use crate::Conformance::Rule::Finalize::Fn as Finalize;
use crate::Conformance::Observe::Ledger::Ledger_Count::Fn as Ledger_Count;
use crate::Conformance::Observe::Named_Observation::Fn as Named_Observation;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
