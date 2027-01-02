//! # Scenario::Runner::Execute::Adapter::HTTPGet: fetch one HTTP URL and compare the status
//!
//! ## Contract
//!
//! - `Fn`: Fetches `url` through `Adapter::HTTP`, records body/json/status and
//!   applies optional typed assertions against the `expect_status` comparison.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Adapter`; the parent module owns
//!   the shared contract.

/// Fetch one HTTP URL and compare the status.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from("dry run: HTTP fetch suppressed"));
	}

	let URL = Arg_Or(Step, Context, "url", "");

	if URL.is_empty() {
		return Error(String::from("http-get needs a url argument"));
	}

	let Timeout = Millis(Step, Context, "timeout_ms", 5000);

	let Expected: u16 = Arg_Or(Step, Context, "expect_status", "200")
		.parse()
		.unwrap_or(200);

	let Sample = Arg(Step, Context, "sample_bytes")
		.and_then(|Value| Value.parse::<usize>().ok())
		.unwrap_or(300);

	match Adapter::HTTP::Fetch(&URL, Timeout) {
		Ok(Fetched) => {
			let Detail = format!(
				"status={} body={}",
				Fetched.Status,
				Truncate_Text(&Fetched.Body, Sample)
			);

			let Observation = serde_json::json!({
				"body": &Fetched.Body,
				"json": &Fetched.JSON,
				"ok": Fetched.OK,
				"status": Fetched.Status,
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
				Fetched.Status == Expected,
				&Detail,
			)
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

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
