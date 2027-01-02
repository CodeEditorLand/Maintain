//! # Scenario::Runner::Execute::Adapter::CDPEvaluate: evaluate one expression through CDP and apply typed assertions
//!
//! ## Contract
//!
//! - `Fn`: Connects the shared CDP client when absent, evaluates the
//!   `expression` argument (default `document.title`), records the value/type
//!   observation, checks the optional `expect` substring and applies the
//!   optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Adapter`; the parent module owns
//!   the shared contract.

/// Evaluate one expression through CDP and apply typed assertions.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: CDP evaluation suppressed",
		));
	}

	let Host = Arg_Or(Step, Context, "host", &Context.Host());

	if State.CDP.is_none() {
		match Adapter::CDP::Client::Connect(
			Arg(Step, Context, "port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port(
					"cdp_port",
					Endpoint::WebView2CDP_DefaultPort,
				)),
			&Host,
			Duration::from_millis(15000),
			Duration::from_millis(20000),
			2000,
			false,
		) {
			Ok(Client) => State.CDP = Some(Client),

			Err(Error_Text) => return Error(Error_Text),
		}
	}

	let Expression =
		Arg_Or(Step, Context, "expression", "document.title");

	let Expect = Arg(Step, Context, "expect");

	let Timeout = Millis(Step, Context, "timeout_ms", 20000);

	let Evaluation = {
		let Some(Client) = State.CDP.as_mut() else {
			return Error(String::from("CDP client unavailable"));
		};

		Client.Evaluate(&Expression, Timeout)
	};

	match Evaluation {
		Ok(Evaluation) => {
			let Value_Text = Evaluation.Value.to_string();

			let Matched = Evaluation.OK
				&& Expect
					.as_deref()
					.map(|Expected| Value_Text.contains(Expected))
					.unwrap_or(true);

			let Detail = if Evaluation.OK {
				format!(
					"value={} type={}",
					Truncate_Text(&Value_Text, 300),
					Evaluation.Type.as_deref().unwrap_or("unknown")
				)
			} else {
				format!(
					"error={}",
					Evaluation
						.Error
						.as_deref()
						.unwrap_or("evaluation failed")
				)
			};

			let Observation = serde_json::json!({
				"error": &Evaluation.Error,
				"ok": Evaluation.OK,
				"type": &Evaluation.Type,
				"value": &Evaluation.Value,
			});

			let Name = Arg_Or(Step, Context, "name", &Step.ID);

			State
				.Observations
				.insert(Name.clone(), Observation.clone());

			Apply_Assertions(
				Step,
				Context,
				State,
				&Observation,
				Some(&Name),
				Matched,
				&Detail,
			)
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

use std::time::Duration;

use Common::Generated::Endpoint;

use crate::Adapter;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Milliseconds::Fn as Millis;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
