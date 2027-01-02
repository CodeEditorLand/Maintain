//! # Scenario::Runner::Execute::Fixture::GitFixture: create one Git fixture, register it by name and observe it
//!
//! ## Contract
//!
//! - `Fn`: Creates a `Fixture::Git::Repository` from `root` (default run
//!   directory) and options built from the
//!   modified/untracked/staged/baseline/git-program/content arguments, records
//!   it by name in `State.Git_Index`, observes it into `State.Observations` and
//!   passes with the fixture/workspace detail.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Fixture`; the parent module owns
//!   the shared contract.

/// Create one Git fixture, register it by name and observe it.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: git fixture creation suppressed",
		));
	}

	let Default_Root = Run_Directory(State, Context);

	let Root = Arg(Step, Context, "root")
		.map(PathBuf::from)
		.unwrap_or(Default_Root);

	let Name = Arg_Or(Step, Context, "name", "git");

	let mut Options = Fixture::Git::Options::New(&Name);

	if let Some(Text) = Arg(Step, Context, "modified_file") {
		Options.Modified_File = Text;
	}

	if let Some(Text) = Arg(Step, Context, "untracked_file") {
		Options.Untracked_File = Text;
	}

	if let Some(Text) = Arg(Step, Context, "staged_file") {
		Options.Staged_File = Some(Text);
	}

	if let Some(Text) = Arg(Step, Context, "baseline_commit") {
		Options.Baseline_Commit =
			!matches!(Text.as_str(), "false" | "0");
	}

	if let Some(Text) = Arg(Step, Context, "git_program") {
		Options.Git_Program = Text;
	}

	if let Some(Text) = Arg(Step, Context, "baseline_content") {
		Options.Baseline_Content = Text;
	}

	if let Some(Text) = Arg(Step, Context, "modified_content") {
		Options.Modified_Content = Text;
	}

	if let Some(Text) = Arg(Step, Context, "untracked_content") {
		Options.Untracked_Content = Text;
	}

	if let Some(Text) = Arg(Step, Context, "staged_content") {
		Options.Staged_Content = Some(Text);
	}

	match Fixture::Git::Repository::Create(&Root, &Options) {
		Ok(Repository) => {
			let Workspace = Repository.Path().display().to_string();

			let Index = State.Git_Fixtures.len();

			State.Git_Index.insert(Name.clone(), Index);

			State.Git_Fixtures.push(Repository);

			let Observation_Name =
				Arg_Or(Step, Context, "observation", &Name);

			let Observation = match State.Git_Fixtures.get(Index) {
				Some(Repository) => {
					match Repository.Observe() {
						Ok(Observation) => Observation,

						Err(Text) => return Error(Text),
					}
				},

				None => {
					return Error(String::from(
						"git fixture registration failed",
					));
				},
			};

			State.Observations.insert(Observation_Name, Observation);

			Pass(format!("fixture={Name} workspace={Workspace}"))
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
