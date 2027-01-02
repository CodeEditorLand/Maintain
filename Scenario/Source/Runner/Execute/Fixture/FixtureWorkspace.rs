//! # Scenario::Runner::Execute::Fixture::FixtureWorkspace: create one workspace fixture and register it
//!
//! ## Contract
//!
//! - `Fn`: Creates a `Fixture::Workspace` from `fixture_root` (default run
//!   directory) and `Fixture::Options` built from the modified/untracked
//!   arguments, registers it in `State.Fixtures` and returns its path.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Fixture`; the parent module owns
//!   the shared contract.

/// Create one workspace fixture and register it.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: fixture creation suppressed",
		));
	}

	let Default_Root = Run_Directory(State, Context);

	let Root = Arg(Step, Context, "fixture_root")
		.map(PathBuf::from)
		.unwrap_or(Default_Root);

	let Name = Arg_Or(Step, Context, "name", "workspace");

	let mut Options = Fixture::Options::New(&Name);

	if let Some(Text) = Arg(Step, Context, "modified_file") {
		Options.Modified_File = Text;
	}

	if let Some(Text) = Arg(Step, Context, "untracked_file") {
		Options.Untracked_File = Text;
	}

	if let Some(Text) = Arg(Step, Context, "modified_content") {
		Options.Modified_Content = Text;
	}

	if let Some(Text) = Arg(Step, Context, "untracked_content") {
		Options.Untracked_Content = Text;
	}

	match Fixture::Workspace::Create_With(&Root, &Options) {
		Ok(Workspace) => {
			let Detail = Workspace.Path().display().to_string();

			State.Fixtures.push(Workspace);

			Pass(Detail)
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

use std::path::PathBuf;

use crate::Fixture;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Path::Run_Directory::Fn as Run_Directory;
