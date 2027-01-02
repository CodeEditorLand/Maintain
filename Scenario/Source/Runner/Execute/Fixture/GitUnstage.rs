//! # Scenario::Runner::Execute::Fixture::GitUnstage: unstage the named paths in one Git fixture and observe it
//!
//! ## Contract
//!
//! - `Fn`: Reads the `fixture` argument (default `git`) and comma-separated
//!   `paths`, refuses an empty path list, unstages them in the fixture and
//!   delegates to `Git_After_Action`.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Fixture`; the parent module owns
//!   the shared contract.

/// Unstage the named paths in one Git fixture and observe it.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from("dry run: git unstage suppressed"));
	}

	let Name = Arg_Or(Step, Context, "fixture", "git");

	let Paths = Parse_Paths(&Arg_Or(Step, Context, "paths", ""));

	if Paths.is_empty() {
		return Error(String::from("git-unstage needs paths"));
	}

	let Result = match Git_Fixture(State, &Name) {
		Ok(Repository) => Repository.Unstage(&Paths),

		Err(Text) => return Error(Text),
	};

	if let Err(Text) = Result {
		return Error(Text);
	}

	Git_After_Action(Step, Context, State, &Name)
}

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Git::After_Action::Fn as Git_After_Action;
use crate::Runner::Step::Git::Fixture::Fn as Git_Fixture;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Parse_Paths::Fn as Parse_Paths;
