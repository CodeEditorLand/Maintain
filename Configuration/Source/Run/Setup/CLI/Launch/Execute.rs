//! # Run::Setup::CLI::Launch::Execute: Start the development command with the resolved environment.

/// Start the development command with the resolved environment.
pub(crate) fn Fn(
	Name:&str,

	_Config:&Configuration::Struct,

	EnvironmentVariables:&HashMap<String, String>,

	RunArgs:&[String],
) -> Type<()> {

	// Whether the profile kind is a debug run.
	let IsDebug = Name.starts_with("debug");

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
		// Tauri validates `frontendDist` (`Target/frontend`) before Cargo runs
		// Mountain's build script, which skips configuration in dev mode; build
		// the Sky pages and materialize the embedded frontend first, exactly as
		// the build path does.
		crate::Build::Driver::CLI::Environment::Prepare_Embedded_Frontend::Fn(
			&LandRoot,

			&EnvironmentVariables,

			IsDebug,
		)?;

		let Override =
			crate::Build::Driver::CLI::Stage::TauriConfigOverride::Fn(
				&EnvironmentVariables,

				None,
			)
			.map_err(Enum::Refused)?;

		CommandArgs.push("--config".to_string());

		CommandArgs.push(Override);
	}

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

	let Code = Stream::Fn(
		ShellCommand.as_str(),

		&SeamArgs,

		&SeamCwd,

		&SeamEnvironment,
	)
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
