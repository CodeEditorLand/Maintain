//! # Scenario::Runner::Execute::Diagnostics: read or reset the shared Hosted diagnostic registry
//!
//! ## Contract
//!
//! - `Fn`: Optionally resets the shared diagnostic registry (`reset`),
//!   snapshots counters/recent records, records the diagnostics observation and
//!   applies the optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute`; the parent module owns the shared
//!   contract.

/// Read or reset the shared Hosted diagnostic registry.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Arg_Or(Step, Context, "reset", "false") == "true" {
		Hosted::Diagnostic::Reset();
	}

	let Snapshot = Hosted::Diagnostic::Read();

	let mut Counters = serde_json::Map::new();

	for (Code, Count) in &Snapshot.Counters {
		Counters.insert(
			Code.As_Str().to_string(),
			serde_json::json!(Count),
		);
	}

	let mut Recent: Vec<Value> = Vec::new();

	for Record in &Snapshot.Recent {
		let Fields: serde_json::Map<String, Value> = Record
			.Fields
			.iter()
			.map(|(Key, Value)| {
				(Key.clone(), Value::String(Value.clone()))
			})
			.collect();

		Recent.push(serde_json::json!({
			"code": Record.Code.As_Str(),
			"correlation": {
				"requestID": Record.Correlation.RequestID,
				"runID": Record.Correlation.RunID,
				"sessionID": Record.Correlation.SessionID,
			},
			"fields": Value::Object(Fields),
			"message": Record.Message,
			"severity": Record.Severity.As_Str(),
			"timestampMillis": Record.TimestampMillis,
		}));
	}

	let Observation = serde_json::json!({
		"counters": Value::Object(Counters),
		"distinct": Snapshot.Distinct,
		"dropped": Snapshot.Dropped,
		"recent": Recent,
		"total": Snapshot.Total,
	});

	let Observation_Name =
		Arg_Or(Step, Context, "observation", "diagnostics");

	State
		.Observations
		.insert(Observation_Name.clone(), Observation.clone());

	let Detail = Truncate_Text(&Observation.to_string(), 600);

	Apply_Assertions(
		Step,
		Context,
		State,
		&Observation,
		Some(&Observation_Name),
		true,
		&Detail,
	)
}

use serde_json::Value;

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
