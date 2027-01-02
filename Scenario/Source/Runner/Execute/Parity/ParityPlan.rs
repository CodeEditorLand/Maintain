//! # Scenario::Runner::Execute::Parity::ParityPlan: build the production-parity planned-run observation
//!
//! ## Contract
//!
//! - `Fn`: Builds the planned run directory, effective extension root,
//!   active/modified/untracked paths and stores the planned-run observation and
//!   `State.Planned_Run`.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Parity`; the parent module owns
//!   the shared contract.

/// Build the production-parity planned-run observation.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	let Run_Dir = Arg(Step, Context, "run_directory")
		.map(PathBuf::from)
		.unwrap_or_else(|| Run_Directory(State, Context));

	let Extension_Source = Arg(Step, Context, "extension_source")
		.unwrap_or_else(|| {
			Context.Extension_Source().display().to_string()
		});

	let Mode = Arg_Or(Step, Context, "extension_mode", "snapshot");

	let Snapshot = Mode == "snapshot";

	let Workspace = Run_Dir.join("workspace");

	let Effective = if Snapshot {
		Run_Dir
			.join("profile-snapshot")
			.join("extensions")
			.display()
			.to_string()
	} else {
		Extension_Source
	};

	let Active = Arg(Step, Context, "active_file")
		.map(PathBuf::from)
		.unwrap_or_else(|| Workspace.join("src").join("app.js"));

	let Modified = Arg_Or(Step, Context, "modified_file", "src/app.js");

	let Untracked = Arg_Or(
		Step,
		Context,
		"untracked_file",
		"notes/untracked-note.txt",
	);

	let Modified_Name = Path::new(&Modified)
		.file_name()
		.map(|Value| Value.to_string_lossy().into_owned())
		.unwrap_or_else(|| Modified.clone());

	let Untracked_Name = Path::new(&Untracked)
		.file_name()
		.map(|Value| Value.to_string_lossy().into_owned())
		.unwrap_or_else(|| Untracked.clone());

	let Planned = serde_json::json!({
		"activeFilePath": Active.display().to_string(),
		"effectiveExtensionRoot": Effective,
		"expectedChangedFiles": [Modified_Name, Untracked_Name],
		"extensionMode": Mode,
		"extensionSnapshotRequired": Snapshot,
		"modifiedFile": Modified,
		"runDirectory": Run_Dir.display().to_string(),
		"untrackedFile": Untracked,
		"workspacePath": Workspace.display().to_string(),
	});

	let Detail = Planned.to_string();

	State.Observations.insert(
		Arg_Or(Step, Context, "observation", "planned-run"),
		Planned.clone(),
	);

	State.Planned_Run = Some(Planned);

	Pass(Detail)
}

use std::path::Path;
use std::path::PathBuf;

use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Path::Run_Directory::Fn as Run_Directory;
