//! # Scenario::Runner::Execute::Adapter::ReplEvaluate: evaluate one JavaScript expression over the REPL and apply typed assertions
//!
//! ## Contract
//!
//! - `Fn`: Connects the shared REPL client when absent, evaluates the
//!   `javascript` argument, records the ok/value observation, checks the
//!   optional `expect` substring and applies the optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Adapter`; the parent module owns
//!   the shared contract.

/// Evaluate one JavaScript expression over the REPL and apply typed assertions.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: REPL evaluation suppressed",
		));
	}

	let Host = Arg_Or(Step, Context, "host", &Context.Host());

	if State.Repl.is_none() {
		let mut Client = Adapter::REPL::Client::New(
			&Host,
			Arg(Step, Context, "port")
				.and_then(|Value| Value.parse::<u16>().ok())
				.unwrap_or(Context.Port(
					"repl_port",
					Endpoint::MountainDebugREPLProbe_DefaultPort,
				)),
		);

		if let Err(Error_Text) =
			Client.Connect(Duration::from_millis(5000))
		{
			return Error(Error_Text);
		}

		State.Repl = Some(Client);
	}

	let JavaScript = Arg_Or(Step, Context, "javascript", "");

	let Expect = Arg(Step, Context, "expect");

	let Timeout = Millis(Step, Context, "timeout_ms", 30000);

	let Reply = {
		let Some(Client) = State.Repl.as_mut() else {
			return Error(String::from("REPL client unavailable"));
		};

		Client.Evaluate(&JavaScript, Timeout)
	};

	match Reply {
		Ok(Reply) => {
			let Value_Text = Reply
				.Value
				.as_ref()
				.map(|Value| Value.to_string())
				.unwrap_or_default();

			let Matched = Reply.OK
				&& Expect
					.as_deref()
					.map(|Expected| Value_Text.contains(Expected))
					.unwrap_or(true);

			let Detail = format!(
				"ok={} value={}",
				Reply.OK,
				Truncate_Text(&Value_Text, 300)
			);

			let Observation = serde_json::json!({
				"error": &Reply.Error,
				"ok": Reply.OK,
				"raw": &Reply.Raw,
				"value": &Reply.Value,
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
