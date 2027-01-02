//! # Scenario::Runner::Execute::Fixture::ExtensionFixture: snapshot and optionally stage one extension fixture
//!
//! ## Contract
//!
//! - `Fn`: Snapshots `extension_source` (default `Context.Extension_Source`)
//!   into `snapshot_root`, optionally stages it, records the snapshot/staged
//!   guards, sets `State.Extension_Root`, records the observation and applies
//!   the optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Fixture`; the parent module owns
//!   the shared contract.

/// Snapshot and optionally stage one extension fixture.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: extension fixture creation suppressed",
		));
	}

	let Source = Arg(Step, Context, "extension_source")
		.map(PathBuf::from)
		.unwrap_or_else(|| Context.Extension_Source());

	let Default_Destination = Run_Directory(State, Context)
		.join("profile-snapshot")
		.join("extensions");

	let Destination = Arg(Step, Context, "snapshot_root")
		.map(PathBuf::from)
		.unwrap_or(Default_Destination);

	let Snapshot =
		match Fixture::Extension::Snapshot(&Source, &Destination) {
			Ok(Snapshot) => Snapshot,

			Err(Text) => return Error(Text),
		};

	State.Extension_Snapshots.push(Snapshot);

	let Stage = Arg_Or(Step, Context, "stage", "true") != "false";

	let Staged = if Stage {
		match Fixture::Extension::Stage(&Destination) {
			Ok(Staged) => Some(Staged),

			Err(Text) => return Error(Text),
		}
	} else {
		None
	};

	let Staged_Directory =
		Staged.as_ref().map(|Item| Item.Path().display().to_string());

	if let Some(Staged) = Staged {
		State.Extension_Fixtures.push(Staged);
	}

	State.Extension_Root = Some(Destination.clone());

	let Observation = serde_json::json!({
		"command": Fixture::Extension::COMMAND_ID,
		"extensionDirectory": Fixture::Extension::EXTENSION_DIRECTORY,
		"extensionId": Fixture::Extension::EXTENSION_ID,
		"extensionRoot": Destination.display().to_string(),
		"extensionSource": Source.display().to_string(),
		"staged": Stage,
		"stagedDirectory": Staged_Directory,
	});

	let Observation_Name =
		Arg_Or(Step, Context, "observation", "extension-fixture");

	State
		.Observations
		.insert(Observation_Name.clone(), Observation.clone());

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

use std::path::PathBuf;

use crate::Fixture;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Path::Run_Directory::Fn as Run_Directory;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
