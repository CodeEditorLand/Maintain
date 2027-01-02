//! # Scenario::Runner::Execute::Fixture::GitObserve: observe one named Git fixture
//!
//! ## Contract
//!
//! - `Fn`: Reads the `fixture` argument (default `git`) and delegates to
//!   `Git_After_Action`.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Fixture`; the parent module owns
//!   the shared contract.

/// Observe one named Git fixture.
pub(in crate::Runner) fn Fn(
	Step: &Step,
	Context: &Context,
	State: &mut State,
) -> Outcome {
	let Name = Arg_Or(Step, Context, "fixture", "git");

	Git_After_Action(Step, Context, State, &Name)
}

use crate::{
	Model::Step,
	Runner::{
		Context::Struct as Context,
		Outcome::Struct as Outcome,
		State::Struct as State,
		Step::{
			Git::After_Action::Fn as Git_After_Action,
			Input::Argument_Or::Fn as Arg_Or,
		},
	},
};
