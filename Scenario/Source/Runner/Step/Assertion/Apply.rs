//! # Scenario::Runner::Step::Assertion::Apply: Applies the optional typed assertions to one observation after the legacy expectation already decided `Base_Matched`.
//!
//! ## Contract
//!
//! - `Fn`: Applies the optional typed assertions to one observation after the
//!   legacy expectation already decided `Base_Matched`.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Assertion`; the parent module owns
//!   the shared contract.

/// Applies the optional typed assertions to one observation after the legacy
/// expectation already decided `Base_Matched`.
pub(in crate::Runner) fn Fn(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Actual: &Value,

	Observation: Option<&str>,

	Base_Matched: bool,

	Detail: &str,
) -> Outcome {
	match Assertions_Argument(Step, Context) {
		Ok(Some(Rules)) => {
			Evaluate_Assertions(
				Step,
				Context,
				State,
				Actual,
				Observation,
				&Rules,
				Base_Matched,
				Detail,
			)
		},

		Ok(None) => {
			if Base_Matched {
				Pass(Detail.to_string())
			} else {
				Fail(Detail.to_string())
			}
		},

		Err(Text) => Error(Text),
	}
}

use serde_json::Value;

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Fail::Fn as Fail;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Argument::Fn as Assertions_Argument;
use crate::Runner::Step::Assertion::Evaluate::Fn as Evaluate_Assertions;
