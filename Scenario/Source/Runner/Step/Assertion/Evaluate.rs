//! # Scenario::Runner::Step::Assertion::Evaluate: Evaluates the typed rules, records the outcome and writes it when the step names an `output` path. `Base_Matched` carries the legacy `expect` verdict so a typed assertion can never turn a failed legacy expectation into a pass.
//!
//! ## Contract
//!
//! - `Fn`: Evaluates the typed rules, records the outcome and writes it when
//!   the step names an `output` path. `Base_Matched` carries the legacy
//!   `expect` verdict so a typed assertion can never turn a failed legacy
//!   expectation into a pass.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Assertion`; the parent module owns
//!   the shared contract.

/// Evaluates the typed rules, records the outcome and writes it when the step
/// names an `output` path. `Base_Matched` carries the legacy `expect`
/// verdict so a typed assertion can never turn a failed legacy expectation
/// into a pass.
pub(in crate::Runner) fn Fn(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Actual: &Value,

	Observation: Option<&str>,

	Rules: &[Assertion::Rule::Enum],

	Base_Matched: bool,

	Detail: &str,
) -> Outcome {
	let Outcome = Assertion::Evaluate_Outcome::Fn(
		Actual,
		Rules,
		&State.Scenario_ID,
		&Step.ID,
		Observation,
	);

	let Assertions_Pass = Outcome.Summary.Failed == 0;

	let Combined = format!("{Detail}; {}", Assertion::Summary_Text::Fn(&Outcome));

	let Passed = Base_Matched && Assertions_Pass;

	State.Outcomes.push(Outcome.clone());

	if let Some(Output) =
		Arg(Step, Context, "output").filter(|Value| !Value.is_empty())
	{
		if let Err(Text) = Write_Outcome(&Outcome, Path::new(&Output)) {
			return Error(Text);
		}
	}

	if Passed { Pass(Combined) } else { Fail(Combined) }
}

use std::path::Path;

use serde_json::Value;

use crate::{
	Assertion,
	Model::Step,
	Runner::{
		Context::Struct as Context,
		Outcome::{
			Error::Fn as Error,
			Fail::Fn as Fail,
			Pass::Fn as Pass,
			Struct as Outcome,
		},
		State::Struct as State,
		Step::{
			Assertion::Write_Outcome::Fn as Write_Outcome,
			Input::Argument::Fn as Arg,
		},
	},
};
