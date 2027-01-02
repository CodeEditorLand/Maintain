//! # Scenario::Runner::Step::Git::After_Action: Observes one named Git fixture, stores the observation and applies the optional typed assertions. `ready_when = "assertions"` polls the fixture until every typed assertion passes or `ready_timeout_ms` expires.
//!
//! ## Contract
//!
//! - `Fn`: Observes one named Git fixture, stores the observation and applies
//!   the optional typed assertions. `ready_when = "assertions"` polls the
//!   fixture until every typed assertion passes or `ready_timeout_ms` expires.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step::Git`; the parent module owns the
//!   shared contract.

/// Observes one named Git fixture, stores the observation and applies the
/// optional typed assertions. `ready_when = "assertions"` polls the fixture
/// until every typed assertion passes or `ready_timeout_ms` expires.
pub(in crate::Runner) fn Fn(
	Step: &Step,

	Context: &Context,

	State: &mut State,

	Name: &str,
) -> Outcome {
	let Observation_Name = Arg_Or(Step, Context, "observation", Name);

	let Poll =
		Arg(Step, Context, "ready_when").as_deref() == Some("assertions");

	let Rules = match Assertions_Argument(Step, Context) {
		Ok(Rules) => Rules,

		Err(Text) => return Error(Text),
	};

	if Poll && Rules.is_none() {
		return Error(format!(
			"step {} git-observe ready_when=assertions needs an assertions argument",
			Step.ID
		));
	}

	let Scenario_ID = State.Scenario_ID.clone();

	let Deadline =
		Instant::now() + Millis(Step, Context, "ready_timeout_ms", 10000);

	let Observation = loop {
		let Current = match Git_Fixture(State, Name) {
			Ok(Repository) => {
				match Repository.Observe() {
					Ok(Observation) => Observation,

					Err(Text) => return Error(Text),
				}
			},

			Err(Text) => return Error(Text),
		};

		if !Poll {
			break Current;
		}

		if let Some(Rules) = &Rules {
			let Outcome = Assertion::Evaluate_Outcome(
				&Current,
				Rules,
				&Scenario_ID,
				&Step.ID,
				Some(&Observation_Name),
			);

			if Outcome.Summary.Failed == 0 {
				break Current;
			}
		}

		if Instant::now() >= Deadline {
			break Current;
		}

		std::thread::sleep(Duration::from_millis(200));
	};

	State.Observations.insert(Observation_Name.clone(), Observation.clone());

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

use std::time::Duration;
use std::time::Instant;

use crate::Assertion;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Assertion::Argument::Fn as Assertions_Argument;
use crate::Runner::Step::Git::Fixture::Fn as Git_Fixture;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Milliseconds::Fn as Millis;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
