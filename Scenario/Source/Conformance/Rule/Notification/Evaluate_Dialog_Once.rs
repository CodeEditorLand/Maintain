//! # Scenario::Conformance::Rule::Notification::Evaluate_Dialog_Once: evaluate the dialog-once-per-request invariant

/// Evaluate the dialog-once-per-request invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Title_Contains: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"dialogCount": 1,
		"ledgerCount": 1,
		"matchingDialogs": 1,
		"titleContains": Title_Contains,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Dialogs = Array_At(Observed, "dialogs");

	let Matching = Dialogs
		.iter()
		.filter(|Dialog| {
			Text_At(Dialog, "title").contains(Title_Contains)
				|| Text_At(Dialog, "text").contains(Title_Contains)
		})
		.count();

	let Count = Number_At(Observed, "dialogCount");

	let Ledger = Ledger_Count(Observed.get("ledger"), None);

	let mut Problems: Vec<String> = Vec::new();

	if Count != Some(1.0) {
		Problems.push(format!("dialogCount={Count:?} (expected 1)"));
	}

	if Matching != 1 {
		Problems.push(format!("matching dialogs={Matching} (expected 1)"));
	}

	if Ledger != Some(1) {
		Problems.push(format!("ledger count={Ledger:?} (expected 1)"));
	}

	Finalize(
		Expected,
		json!({
			"dialogCount": Count,
			"dialogs": Dialogs.len(),
			"ledgerCount": Ledger,
			"matchingDialogs": Matching,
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
use crate::Conformance::Observe::JSON::Number_At::Fn as Number_At;
use crate::Conformance::Observe::JSON::Text_At::Fn as Text_At;
