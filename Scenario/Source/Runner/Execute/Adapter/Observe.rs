//! # Scenario::Runner::Execute::Adapter::Observe: evaluate one named CDP observer and apply typed assertions
//!
//! ## Contract
//!
//! - `Fn`: Connects the shared CDP client when absent, evaluates the named
//!   `observer` expression (with `ready_when`, `ready_path` or assertion
//!   polling) until ready or the ready timeout, stores the observation and
//!   applies the optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Adapter`; the parent module owns
//!   the shared contract.

/// Evaluate one named CDP observer and apply typed assertions.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: observer evaluation suppressed",
		));
	}

	let Observer_Name = Arg_Or(Step, Context, "observer", "");

	let Some(Expression) = Observer::Expression(&Observer_Name) else {
		return Error(format!(
			"unknown observer `{Observer_Name}`; observers: {}",
			Observer::Identifiers().join(", ")
		));
	};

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

	let Timeout = Millis(Step, Context, "timeout_ms", 20000);

	let Ready_When = Arg(Step, Context, "ready_when");

	let Poll_Assertions = Ready_When.as_deref() == Some("assertions");

	let Ready_Path = Arg(Step, Context, "ready_path").or_else(|| {
		match Ready_When.as_deref() {
			Some(Value) if Value != "assertions" => {
				Some(Value.to_string())
			},

			_ => None,
		}
	});

	let Rules = match Assertions_Argument(Step, Context) {
		Ok(Rules) => Rules,

		Err(Text) => return Error(Text),
	};

	if Poll_Assertions && Rules.is_none() {
		return Error(format!(
			"step {} observe ready_when=assertions needs an assertions argument",
			Step.ID
		));
	}

	let Ready_Timeout =
		Millis(Step, Context, "ready_timeout_ms", 20000);

	let Deadline = Instant::now() + Ready_Timeout;

	let Name = Arg_Or(Step, Context, "name", &Step.ID);

	let mut Last: Value;

	let mut Ready = Ready_Path.is_none() && !Poll_Assertions;

	loop {
		let Some(Client) = State.CDP.as_mut() else {
			return Error(String::from("CDP client unavailable"));
		};

		match Client.Evaluate(Expression, Timeout) {
			Ok(Evaluation) => {
				if !Evaluation.OK {
					return Error(format!(
						"observer `{Observer_Name}` failed: {}",
						Evaluation
							.Error
							.as_deref()
							.unwrap_or("evaluation failed")
					));
				}

				Last = Evaluation.Value;
			},

			Err(Error_Text) => return Error(Error_Text),
		}

		if let Some(Path_Text) = &Ready_Path {
			if Assertion::Resolve_Path(&Last, Path_Text)
				.as_ref()
				.map(Is_Ready)
				.unwrap_or(false)
			{
				Ready = true;

				break;
			}
		} else if Poll_Assertions {
			if let Some(Rules) = &Rules {
				if Assertion::Evaluate_Outcome(
					&Last,
					Rules,
					&State.Scenario_ID,
					&Step.ID,
					Some(&Name),
				)
				.Summary
				.Failed
					== 0
				{
					Ready = true;

					break;
				}
			}
		} else {
			Ready = true;

			break;
		}

		if Instant::now() >= Deadline {
			break;
		}

		std::thread::sleep(Duration::from_millis(300));
	}

	State.Observations.insert(Name.clone(), Last.clone());

	let Detail = Truncate_Text(&Last.to_string(), 600);

	Apply_Assertions(
		Step,
		Context,
		State,
		&Last,
		Some(&Name),
		Ready,
		&Detail,
	)
}

use std::time::Duration;
use std::time::Instant;

use Common::Generated::Endpoint;
use serde_json::Value;

use crate::Adapter;
use crate::Assertion;
use crate::Model::Step;
use crate::Observer;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Assertion::Argument::Fn as Assertions_Argument;
use crate::Runner::Step::Assertion::Is_Ready::Fn as Is_Ready;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Milliseconds::Fn as Millis;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
