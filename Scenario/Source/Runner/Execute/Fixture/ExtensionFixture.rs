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
pub(in crate::Runner) fn Fn(
	Step: &Step,
	Context: &Context,
	State: &mut State,
) -> Outcome {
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

	let Snapshot = match Fixture::Extension::Snapshot(&Source, &Destination) {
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

use std::path::PathBuf;

use crate::{
	Fixture,
	Model::Step,
	Runner::{
		Context::Struct as Context,
		Outcome::{Error::Fn as Error, Skip::Fn as Skip, Struct as Outcome},
		State::Struct as State,
		Step::{
			Assertion::Apply::Fn as Apply_Assertions,
			Input::{Argument::Fn as Arg, Argument_Or::Fn as Arg_Or},
			Path::Run_Directory::Fn as Run_Directory,
			Truncate_Text::Fn as Truncate_Text,
		},
	},
};
