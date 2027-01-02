//! # Scenario::Runner::Execute::Process::ExtensionSuite: launch every selected extension suite row from a Rest manifest
//!
//! ## Contract
//!
//! - `Fn`: Reads the manifest, selects the `suite` rows, resolves each suite
//!   against a fresh workspace/user-data directory, runs the packaged
//!   executable through `Adapter::Process::Run`, writes each suite log, records
//!   the extension-suite observation and applies the optional typed assertions.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Process`; the parent module owns
//!   the shared contract.

/// Launch every selected extension suite row from a Rest manifest.
pub(in crate::Runner) fn Fn(
	Step: &Step,
	Context: &Context,
	State: &mut State,
) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: extension-suite launch suppressed",
		));
	}

	let Package_Directory = match Arg(Step, Context, "package_directory") {
		Some(Text) if !Text.trim().is_empty() => PathBuf::from(Text),

		_ => {
			return Error(String::from(
				"extension-suite needs package_directory (--Scenario-Argument package_directory=...)",
			));
		},
	};

	let Manifest_Path = match Arg(Step, Context, "manifest") {
		Some(Text) if !Text.trim().is_empty() => PathBuf::from(Text),

		_ => {
			return Error(String::from(
				"extension-suite needs manifest (--Scenario-Argument manifest=<staged>/out/vs/land-test/manifest.json)",
			));
		},
	};

	let Manifest: Value = match std::fs::read_to_string(&Manifest_Path)
		.map_err(|Why| {
			format!(
				"extension-suite manifest {}: {Why}",
				Manifest_Path.display()
			)
		})
		.and_then(|Text| {
			serde_json::from_str::<Value>(&Text).map_err(|Why| {
				format!(
					"extension-suite manifest {} is not JSON: {Why}",
					Manifest_Path.display()
				)
			})
		}) {
		Ok(Value) => Value,

		Err(Text) => return Error(Text),
	};

	let Target_Root = Arg(Step, Context, "target_root")
		.filter(|Text| !Text.trim().is_empty())
		.map(PathBuf::from)
		.unwrap_or_else(|| Extension_Suite_Target_Root(&Manifest_Path));

	let Selected = match Arg(Step, Context, "suite")
		.filter(|Text| !Text.trim().is_empty())
	{
		Some(Text) => Parse_Paths(&Text),

		None => Vec::new(),
	};

	let Suites = match Extension_Suite_Rows(&Manifest, &Selected) {
		Ok(Rows) => Rows,

		Err(Text) => return Error(Text),
	};

	let Package = ProductionParity::Inspect_Package(&Package_Directory);

	let Executable_Text = Package
		.get("executablePath")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	if Executable_Text.is_empty() || !Path::new(&Executable_Text).is_file() {
		return Error(format!(
			"extension-suite packaged Mountain executable missing under {}",
			Package_Directory.display()
		));
	}

	let Expected_Code =
		Arg_Or(Step, Context, "expect_code", "0").parse::<i32>().unwrap_or(0);

	let Timeout = Arg(Step, Context, "timeout_ms")
		.and_then(|Text| Text.parse::<u64>().ok())
		.map(Duration::from_millis);

	let Run_Dir = Run_Directory(State, Context).join("extension-suites");

	let User_Data_Root = Arg(Step, Context, "user_data_dir")
		.filter(|Text| !Text.trim().is_empty())
		.map(PathBuf::from);

	let mut Results: Vec<Value> = Vec::new();

	let mut Passed = 0usize;

	for Suite in Suites {
		let ID =
			Suite.get("id").and_then(Value::as_str).unwrap_or("").to_string();

		let Suite_Dir = Run_Dir.join(Sanitize_File_Name(&ID));

		let Workspace = if Suite
			.get("launch")
			.and_then(|Launch| Launch.get("workspaceKind"))
			.and_then(Value::as_str)
			== Some("temporary")
		{
			let Workspace_Directory = Suite_Dir.join("workspace");

			match std::fs::create_dir_all(&Workspace_Directory) {
				Ok(()) => Some(Workspace_Directory),

				Err(Why) => {
					return Error(format!(
						"extension-suite workspace {}: {Why}",
						Workspace_Directory.display()
					));
				},
			}
		} else {
			if let Err(Why) = std::fs::create_dir_all(&Suite_Dir) {
				return Error(format!(
					"extension-suite directory {}: {Why}",
					Suite_Dir.display()
				));
			}

			None
		};

		let User_Data = User_Data_Root
			.clone()
			.unwrap_or_else(|| Suite_Dir.join("userdata"));

		if let Err(Why) = std::fs::create_dir_all(&User_Data) {
			return Error(format!(
				"extension-suite user data directory {}: {Why}",
				User_Data.display()
			));
		}

		let Arguments = match Extension_Suite_Arguments(
			&Suite,
			&Target_Root,
			Workspace.as_deref(),
			Some(&User_Data),
		) {
			Ok(Arguments) => Arguments,

			Err(Text) => return Error(Text),
		};

		let Completed = match Adapter::Process::Run(
			Path::new(&Executable_Text),
			&Arguments,
			Some(Package_Directory.as_path()),
			&[],
			Timeout,
		) {
			Ok(Completed) => Completed,

			Err(Text) => return Error(Text),
		};

		let Stdout_Log = Suite_Dir.join("stdout.log");

		let Stderr_Log = Suite_Dir.join("stderr.log");

		let _ = std::fs::write(&Stdout_Log, &Completed.Stdout);

		let _ = std::fs::write(&Stderr_Log, &Completed.Stderr);

		let Matched = Completed.Exit_Code == Some(Expected_Code);

		if Matched {
			Passed += 1;
		}

		Results.push(serde_json::json!({
			"arguments": &Arguments,
			"elapsedMilliseconds": Completed.Elapsed_Milliseconds,
			"exitCode": Completed.Exit_Code,
			"id": &ID,
			"passed": Matched,
			"status": &Completed.Status,
			"stderrLog": Stderr_Log.display().to_string(),
			"stdoutLog": Stdout_Log.display().to_string(),
		}));
	}

	let Total = Results.len();

	let Failed = Total - Passed;

	let Observation = serde_json::json!({
		"failed": Failed,
		"manifest": Manifest_Path.display().to_string(),
		"packageDirectory": Package_Directory.display().to_string(),
		"passed": Passed,
		"passedAll": Total > 0 && Failed == 0,
		"results": &Results,
		"schema": "land.extension-suite-observation/1",
		"targetRoot": Target_Root.display().to_string(),
		"total": Total,
	});

	let Observation_Name =
		Arg_Or(Step, Context, "observation", "extension-suite");

	State.Observations.insert(Observation_Name.clone(), Observation.clone());

	let Detail = Truncate_Text(&Observation.to_string(), 600);

	Apply_Assertions(
		Step,
		Context,
		State,
		&Observation,
		Some(&Observation_Name),
		Total > 0 && Failed == 0,
		&Detail,
	)
}

use std::{
	path::{Path, PathBuf},
	time::Duration,
};

use serde_json::Value;

use crate::{
	Adapter,
	Model::Step,
	ProductionParity,
	Runner::{
		Context::Struct as Context,
		ExtensionSuite::{
			Arguments::Fn as Extension_Suite_Arguments,
			Rows::Fn as Extension_Suite_Rows,
			Target_Root::Fn as Extension_Suite_Target_Root,
		},
		Outcome::{Error::Fn as Error, Skip::Fn as Skip, Struct as Outcome},
		State::Struct as State,
		Step::{
			Assertion::Apply::Fn as Apply_Assertions,
			Input::{
				Argument::Fn as Arg,
				Argument_Or::Fn as Arg_Or,
				Parse_Paths::Fn as Parse_Paths,
			},
			Path::{
				Run_Directory::Fn as Run_Directory,
				Sanitize_File_Name::Fn as Sanitize_File_Name,
			},
			Truncate_Text::Fn as Truncate_Text,
		},
	},
};
