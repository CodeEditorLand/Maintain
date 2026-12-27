//! # Run::Setup::CLI::Launch::Execute: Start the development command with the resolved environment.
//!
//! ## Contract
//!
//! - `Fn(Name, Config, EnvironmentVariables, RunArgs) -> Type<()>`: publish the
//!   provider globals, resolve the debug/dev command with its Tauri override,
//!   attach the polling watcher when hot reload or watch mode is enabled, and
//!   stream the child to exit, restarting it on the debounced change generation
//!   through `Runtime::Command::Stream::Supervised`.
//! - `MUST` refresh `Target/Run/reload.signal` through
//!   `Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Attach::Fn` when a
//!   watched configuration input changes.
//! - `MUST` keep the plain `Runtime::Command::Stream::Fn` when neither hot
//!   reload nor watch mode is enabled (mechanism: the `None` arm of `Reload`).

/// Start the development command with the resolved environment.
pub(crate) fn Fn(
	Name:&str,

	_Config:&Configuration::Struct,

	EnvironmentVariables:&HashMap<String, String>,

	RunArgs:&[String],
) -> Type<()> {
	// Whether the profile kind is a debug run.
	let IsDebug = crate::Configuration::Profile::Kind::Is_Debug(Name);

	let SeamCwd = std::env::current_dir().map_err(|Cause| {
		Enum::Refused(format!("No working directory: {}", Cause))
	})?;

	let LandRoot = crate::Runtime::Root::Fn::Fn()?;

	// Publish the same provider-owned Increment and define globals `Build`
	// gives its children, so the dev command and the Sky/Cocoon it starts
	// resolve the same cache keys and defines.
	let mut EnvironmentVariables = EnvironmentVariables.clone();

	crate::Build::Driver::CLI::Environment::Publish_Environment::Fn(
		&LandRoot,
		&mut EnvironmentVariables,
	);

	// The Rest tree and the materialized frontend show the same variant icon
	// Tauri uses, including routes that do not start a Tauri child.
	crate::Icon::Workbench::Publish_Environment(
		&LandRoot,
		&EnvironmentVariables,
	)
	.map_err(|Cause| Enum::Refused(format!("workbench icon: {Cause}")))?;

	// The command a development run starts.
	let RunCommand = match IsDebug {
		true => "pnpm tauri dev",

		false => "pnpm dev",
	};

	let mut CommandArgs:Vec<String> =
		RunCommand.split_whitespace().map(|Item| Item.to_string()).collect();

	CommandArgs.extend(RunArgs.iter().cloned());

	// Tauri reads `tauri.conf.json` before the build script runs. Pass the
	// same per-host `--config` override `Build` passes, so a dev route that
	// falls back to the localhost plugin (no `devUrl`) resolves the embedded
	// `frontendDist` and resource map instead of an empty asset map.
	if IsDebug {
		// Clear Tauri's additive resource copy destination before the dev child
		// copies the current resource map into `Target/debug/Static`.
		let Removed = crate::Build::Transaction::Mountain::Tauri::Clear_Resource_Destination::Fn(
			&LandRoot,
			true,
		)
		.map_err(Enum::Refused)?;

		for Each in Removed {
			println!(
				"Cleared stale Tauri resource destination: {}",
				Each.display()
			);
		}

		// Tauri validates `frontendDist` (`Target/frontend`) before Cargo runs
		// Mountain's build script, which skips configuration in dev mode; build
		// the Sky pages and materialize the embedded frontend first, exactly as
		// the build path does.
		crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn(
			&LandRoot,
			&EnvironmentVariables,
			IsDebug,
		)?;

		let Icons = crate::Build::Driver::CLI::Stage::Icon::Fn(
			&LandRoot,
			&EnvironmentVariables,
		)?;

		let Override =
			crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn(
				&EnvironmentVariables,
				Icons.as_ref(),
			)
			.map_err(Enum::Refused)?;

		CommandArgs.push("--config".to_string());

		CommandArgs.push(Override);
	}

	// `pnpm tauri dev` reads `--features` from the command line, not the
	// `CargoFeatures` environment variable the build paths publish: forward the
	// resolved set exactly as `Stage::Execute` and
	// `Build::Transaction::Process` do for `pnpm tauri build`, leaving a
	// caller-supplied `--features`/`-f` untouched.
	if CommandArgs.len() >= 3
		&& CommandArgs[0] == "pnpm"
		&& CommandArgs[1] == "tauri"
		&& CommandArgs[2] == "dev"
	{
		if let Some(Features) = EnvironmentVariables
			.get("CargoFeatures")
			.map(|Value| Value.trim())
			.filter(|Value| !Value.is_empty())
		{
			if !CommandArgs
				.iter()
				.any(|Item| Item == "--features" || Item == "-f")
			{
				CommandArgs.push("--features".to_string());

				CommandArgs.push(Features.to_string());
			}
		}
	}

	// The switches reach the child through its environment; Maintain also
	// watches the configuration inputs itself when either is enabled,
	// refreshes the reload signal file on a change and restarts the child on
	// the debounced change generation, exactly as the standalone run does.
	// When neither switch is enabled no watcher or supervisor is used.
	let Reload = match crate::Run::Values::Environment::Switch::HotReload::Fn(
		&EnvironmentVariables,
	) || crate::Run::Values::Environment::Switch::Watch::Fn(
		&EnvironmentVariables,
	) {
		true => Some(
			crate::Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Attach(
				&LandRoot,
			)
			.map_err(|Cause| {
				Enum::Refused(format!("hot-reload watcher: {Cause}"))
			})?,
		),

		false => None,
	};

	println!("Executing: {}", CommandArgs.join(" "));

	println!("With environment variables:");

	for (Key, Value) in EnvironmentVariables.iter().take(10) {
		println!(" {}={}", Key, Value);
	}

	match EnvironmentVariables.len() > 10 {
		true => {
			println!(" ... and {} more", EnvironmentVariables.len() - 10);
		},

		false => {},
	}

	let (ShellCommand, Args) = CommandArgs
		.split_first()
		.ok_or_else(|| Enum::Refused("Empty command".to_string()))?;

	let SeamArgs:Vec<&str> = Args.iter().map(|Item| Item.as_str()).collect();

	// Pass every resolved variable to the child.
	let mut SeamEnvironment:Vec<(&str, &str)> = EnvironmentVariables
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	// Mark that the environment was merged.
	SeamEnvironment.push(("MAINTAIN_RUN_MODE", "true"));

	let Generation = Reload.as_ref().map(|Each| &Each.Generation);

	let Code = match Generation {
		Some(Generation) => {
			let Policy = crate::Runtime::Command::Supervise::Policy::Fn();

			Stream::Supervised(
				ShellCommand.as_str(),
				&SeamArgs,
				&SeamCwd,
				&SeamEnvironment,
				&**Generation,
				&Policy,
			)
		},

		None => {
			Stream::Fn(
				ShellCommand.as_str(),
				&SeamArgs,
				&SeamCwd,
				&SeamEnvironment,
			)
		},
	}
	.map_err(|Cause| {
		Enum::Command(format!(
			"Failed to execute run command ({}): {}",
			ShellCommand, Cause
		))
	})?;

	match Code == 0 {
		true => {
			println!("\n{}", "Run completed successfully!".green());

			Ok(())
		},

		false => {
			Err(Enum::Command(format!("Run failed with exit code: {}", Code)))
		},
	}
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use crate::{
	CLI::Run::Contract::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
	Runtime::{
		Command::Stream,
		Error::{Enum, Result::Type},
	},
};
