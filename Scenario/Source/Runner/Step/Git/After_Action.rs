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
			let Outcome = Assertion::Evaluate_Outcome::Fn(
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

use std::time::{Duration, Instant};

use crate::{
	Assertion,
	Model::Step,
	Runner::{
		Context::Struct as Context,
		Outcome::{Error::Fn as Error, Struct as Outcome},
		State::Struct as State,
		Step::{
			Assertion::{
				Apply::Fn as Apply_Assertions,
				Argument::Fn as Assertions_Argument,
			},
			Git::Fixture::Fn as Git_Fixture,
			Input::{
				Argument::Fn as Arg,
				Argument_Or::Fn as Arg_Or,
				Milliseconds::Fn as Millis,
			},
			Truncate_Text::Fn as Truncate_Text,
		},
	},
};
