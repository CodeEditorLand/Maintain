//! # Scenario::Runner::Execute::Assertion::Assert: evaluate typed assertions against an actual JSON value or captured observation
//!
//! ## Contract
//!
//! - `Fn`: Reads the `actual` JSON argument or the named captured observation,
//!   parses the optional `assertions` argument and evaluates the typed rules
//!   through `Evaluate_Assertions`; missing assertions are an error.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Assertion`; the parent module owns
//!   the shared contract.

/// Evaluate typed assertions against an actual JSON value or captured
/// observation.
pub(in crate::Runner) fn Fn(
	Step: &Step,
	Context: &Context,
	State: &mut State,
) -> Outcome {
	let Actual = match Arg(Step, Context, "actual") {
		Some(Text) => {
			match serde_json::from_str::<Value>(&Text) {
				Ok(Value) => Value,

				Err(Parse_Error) => {
					return Error(format!("assert actual JSON: {Parse_Error}"));
				},
			}
		},

		None => {
			match Arg(Step, Context, "observation")
				.and_then(|Name| State.Observations.get(&Name).cloned())
			{
				Some(Value) => Value,

				None => {
					return Error(String::from(
						"assert needs actual JSON or a captured observation",
					));
				},
			}
		},
	};

	let Observation = Arg(Step, Context, "observation");

	match Assertions_Argument(Step, Context) {
		Ok(Some(Rules)) => {
			Evaluate_Assertions(
				Step,
				Context,
				State,
				&Actual,
				Observation.as_deref(),
				&Rules,
				true,
				"assert",
			)
		},

		Ok(None) => {
			Error(format!(
				"step {} action assert needs an assertions argument",
				Step.ID
			))
		},

		Err(Text) => Error(Text),
	}
}

use serde_json::Value;

use crate::{
	Model::Step,
	Runner::{
		Context::Struct as Context,
		Outcome::{Error::Fn as Error, Struct as Outcome},
		State::Struct as State,
		Step::{
			Assertion::{
				Argument::Fn as Assertions_Argument,
				Evaluate::Fn as Evaluate_Assertions,
			},
			Input::Argument::Fn as Arg,
		},
	},
};
