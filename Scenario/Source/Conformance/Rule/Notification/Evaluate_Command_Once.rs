//! # Scenario::Conformance::Rule::Notification::Evaluate_Command_Once: evaluate the command-executed-once invariant

/// Evaluate the command-executed-once invariant.
pub(in super::super) fn Fn(
	Observations: &BBTreeMap<String, Value>,

	Observation: &str,

	Command_ID: &str,
) -> (Value, Value, bool, String) {
	let Expected = json!({
		"commandId": Command_ID,
		"executionCount": 1,
		"registered": true,
	});

	let Observed = match Named_Observation(Observations, Observation) {
		Ok(Value) => Value,

		Err(Message) => return (Expected, Value::Null, false, Message),
	};

	let Registered: Vec<String> = Array_At(Observed, "registeredCommands")
		.iter()
		.map(|Item| Item.as_str().unwrap_or("").to_string())
		.collect();

	let Ledger = Ledger_Count(Observed.get("ledger"), Some(Command_ID));

	let mut Problems: Vec<String> = Vec::new();

	if !Registered.iter().any(|Item| Item == Command_ID) {
		Problems.push(format!("command `{Command_ID}` is not registered"));
	}

	if Ledger != Some(1) {
		Problems
			.push(format!("command execution count={Ledger:?} (expected 1)"));
	}

	Finalize(
		Expected,
		json!({
			"executionCount": Ledger,
			"registered": Registered.iter().any(|Item| Item == Command_ID),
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
