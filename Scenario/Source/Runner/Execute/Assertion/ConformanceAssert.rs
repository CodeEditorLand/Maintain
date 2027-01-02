//! # Scenario::Runner::Execute::Assertion::ConformanceAssert: evaluate conformance invariants over captured observations
//!
//! ## Contract
//!
//! - `Fn`: Parses the `invariants` argument, folds an optional `actual` JSON
//!   argument into the captured observations, evaluates the conformance
//!   invariants, records the outcome, writes an optional `output` path and
//!   returns `Pass` when no invariant failed.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Assertion`; the parent module owns
//!   the shared contract.

/// Evaluate conformance invariants over captured observations.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Invariants = match Arg(Step, Context, "invariants") {
		Some(Text) if !Text.trim().is_empty() => {
			match Conformance::Parse_List(&Text) {
				Ok(Rules) => Rules,

				Err(Error_Text) => return Error(Error_Text),
			}
		},

		_ => {
			return Error(format!(
				"step {} action conformance-assert needs an invariants argument",
				Step.ID
			));
		},
	};

	let mut Observations = State.Observations.clone();

	if let Some(Text) = Arg(Step, Context, "actual") {
		match serde_json::from_str::<Value>(&Text) {
			Ok(Value) => {
				Observations.insert(String::from("actual"), Value);
			},

			Err(Parse_Error) => {
				return Error(format!(
					"conformance-assert actual JSON: {Parse_Error}"
				));
			},
		}
	}

	let Outcome = Conformance::Evaluate_Outcome(
		&Observations,
		&Invariants,
		&State.Scenario_ID,
		&Step.ID,
	);

	let Passed = Outcome.Summary.Failed == 0;

	let Detail = Conformance::Summary_Text(&Outcome);

	State.Outcomes.push(Outcome.clone());

	if let Some(Output) =
		Arg(Step, Context, "output").filter(|Value| !Value.is_empty())
	{
		if let Err(Error_Text) =
			Write_Outcome(&Outcome, Path::new(&Output))
		{
			return Error(Error_Text);
		}
	}

	if Passed { Pass(Detail) } else { Fail(Detail) }
}

use std::path::Path;

use serde_json::Value;

use crate::Conformance;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Fail::Fn as Fail;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Write_Outcome::Fn as Write_Outcome;
use crate::Runner::Step::Input::Argument::Fn as Arg;
