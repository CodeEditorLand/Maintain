//! # Scenario::Runner::Execute::Process::PackagedLaunch: launch the packaged Mountain app and record its observation
//!
//! ## Contract
//!
//! - `Fn`: Resolves the workspace (explicit `workspace`, named Git fixture,
//!   last fixture or a new workspace fixture), the extension root/mode, host
//!   and ports, launches the packaged app through `Adapter::Packaged::Launch`,
//!   records the observation, stores the launched handle and applies the
//!   optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Process`; the parent module owns
//!   the shared contract.

/// Launch the packaged Mountain app and record its observation.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: packaged launch suppressed",
		));
	}

	let Some(Directory) = Arg(Step, Context, "package_directory")
	else {
		return Error(String::from(
			"packaged-launch needs an explicit package_directory (--Scenario-Argument package_directory=...)",
		));
	};

	let Name = Arg_Or(Step, Context, "name", "packaged-mountain");

	let Arguments =
		Split_Arguments(&Arg_Or(Step, Context, "arguments", ""));

	let Workspace = if let Some(Text) = Arg(Step, Context, "workspace")
	{
		PathBuf::from(Text)
	} else if let Some(Fixture_Name) = Arg(Step, Context, "fixture") {
		match Git_Fixture(State, &Fixture_Name) {
			Ok(Repository) => Repository.Path().to_path_buf(),

			Err(Text) => return Error(Text),
		}
	} else if let Some(Workspace) = State.Fixtures.last() {
		Workspace.Path().to_path_buf()
	} else if let Some(Repository) = State.Git_Fixtures.last() {
		Repository.Path().to_path_buf()
	} else {
		let Default_Root = Run_Directory(State, Context);

		match Fixture::Workspace::Create_With(
			&Default_Root,
			&Fixture::Options::New("workspace"),
		) {
			Ok(Workspace) => {
				let Path = Workspace.Path().to_path_buf();

				State.Fixtures.push(Workspace);

				Path
			},

			Err(Text) => return Error(Text),
		}
	};

	let Extension_Root = Arg(Step, Context, "extension_root")
		.map(PathBuf::from)
		.or_else(|| State.Extension_Root.clone());

	let Extension_Mode = Arg_Or(
		Step,
		Context,
		"extension_mode",
		if Extension_Root.is_some() { "snapshot" } else { "live" },
	);

	if Extension_Mode == "snapshot" && Extension_Root.is_none() {
		return Error(String::from(
			"packaged-launch snapshot mode needs extension_root or a prior extension-fixture step",
		));
	}

	let Host = Arg_Or(Step, Context, "host", &Context.Host());

	let CDP_Port = Arg(Step, Context, "cdp_port")
		.and_then(|Value| Value.parse::<u16>().ok())
		.unwrap_or(
			Context.Port("cdp_port", Endpoint::WebView2CDP_DefaultPort),
		);

	let REPL_Port = Arg(Step, Context, "repl_port")
		.and_then(|Value| Value.parse::<u16>().ok())
		.unwrap_or(Context.Port(
			"repl_port",
			Endpoint::MountainDebugREPLProbe_DefaultPort,
		));

	let Ready_Timeout =
		Millis(Step, Context, "ready_timeout_ms", 60000);

	let Grace = Millis(Step, Context, "grace_ms", 500);

	let Stdout_Log = match Log_Path(
		Step,
		Context,
		State,
		"stdout_log",
		&Name,
		"stdout.log",
	) {
		Ok(Path_Buf) => Path_Buf,

		Err(Text) => return Error(Text),
	};

	let Stderr_Log = match Log_Path(
		Step,
		Context,
		State,
		"stderr_log",
		&Name,
		"stderr.log",
	) {
		Ok(Path_Buf) => Path_Buf,

		Err(Text) => return Error(Text),
	};

	let Request = Adapter::Packaged::Request {
		Name: Name.clone(),

		Package_Directory: PathBuf::from(&Directory),

		Workspace: Workspace.clone(),

		Arguments: Arguments.clone(),

		Extension_Root: Extension_Root.clone(),

		Extension_Mode: Extension_Mode.clone(),

		Host,

		CDP_Port,

		REPL_Port,

		Stdout_Log: Some(Stdout_Log),

		Stderr_Log: Some(Stderr_Log),

		Ready_Timeout,

		Grace,
	};

	match Adapter::Packaged::Launch(&Request) {
		Ok(Launched) => {
			let Observation = serde_json::json!({
				"cdpPort": Launched.CDP_Port,
				"environment": &Launched.Environment,
				"executablePath": Launched.Executable_Path.display().to_string(),
				"executableSHA256": &Launched.Executable_SHA256,
				"extensionMode": Extension_Mode,
				"extensionRoot": Launched.Extension_Root.as_ref().map(|Value| Value.display().to_string()),
				"launchExecuted": Launched.Launch_Executed,
				"name": Name,
				"packageDirectory": Launched.Package_Directory.display().to_string(),
				"pid": Launched.PID,
				"processID": Launched.PID,
				"replPort": Launched.REPL_Port,
				"validation": {
					"failed": &Launched.Validation.Failed,
					"pass": Launched.Validation.Pass,
				},
				"workspace": Launched.Workspace.display().to_string(),
			});

			let Observation_Name =
				Arg_Or(Step, Context, "observation", "launch");

			State
				.Observations
				.insert(Observation_Name.clone(), Observation.clone());

			let Detail = Truncate_Text(&Observation.to_string(), 600);

			State.Launched = Some(Launched);

			Apply_Assertions(
				Step,
				Context,
				State,
				&Observation,
				Some(&Observation_Name),
				true,
				&Detail,
			)
		},

		Err(Text) => Error(Text),
	}
}

use std::path::PathBuf;

use Common::Generated::Endpoint;

use crate::Adapter;
use crate::Fixture;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Assertion::Apply::Fn as Apply_Assertions;
use crate::Runner::Step::Git::Fixture::Fn as Git_Fixture;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Milliseconds::Fn as Millis;
use crate::Runner::Step::Input::Split_Arguments::Fn as Split_Arguments;
use crate::Runner::Step::Path::Log_Path::Fn as Log_Path;
use crate::Runner::Step::Path::Run_Directory::Fn as Run_Directory;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
