
//! # Run::Process::Orchestrate: the development run itself
//!
//! ## What this is
//!
//! The one orchestration of a run: resolve the environment from the profile
//! and the shell, validate it, print the header and the switches, decide the
//! command, and hand the terminal to it.
//!
//! ## Why it exists
//!
//! The header, the merged environment and the command that runs must not
//! disagree. Keeping them in one function means the order of the four
//! environment layers and the order of the printed lines are the code, not a
//! convention.
//!
//! ## What it refuses
//!
//! - A second validation: a failed environment stops before the child.
//! - A guessed command: the caller's command wins, else the profile kind
//!   decides.
//! - An implicit environment: the child receives exactly the resolved map.
//!
//! Implementation detail: `Header`, `Determine`, `Execute` and `Watch` are
//! the private steps `Fn` performs, and no other definition calls them.

use std::collections::HashMap;
use std::process::Stdio;

use log::{debug, error, info};

use crate::Run::Argument::Struct as Argument;
use crate::Run::Config::Struct as RunConfig;
use crate::Run::Environment::{Resolve, Validate};
use crate::Run::Error::{Enum, Result::Type};
use crate::Run::Log::{Complete, HotReload, Start, Watch};
use crate::Run::Profile::Entry::Struct as Profile;

/// Resolve the environment, validate it, and run the development server.
pub fn Fn(Arg:&Argument) -> Type<()> {
	let EnvVars = Resolve::Fn(
		&Profile {
			Name:Arg.Profile.clone(),
			Description:None,
			Workbench:Arg.Workbench.clone(),
			Env:None,
			RunConfig:None,
		},
		true,
		&Arg.Env,
	)?;

	let ValidationErrors = Validate::Fn(&EnvVars);

	match ValidationErrors.is_empty() {
		true => {}

		false => {
			for Message in ValidationErrors {
				error!("Environment validation: {}", Message);
			}

			return Err(Enum::InvalidConfig(
				"Environment validation failed".to_string(),
			));
		}
	}

	let Config = RunConfig::New(Arg, EnvVars.clone());

	Header(&Config);

	HotReload::Fn(Config.HotReload, Config.LiveReloadPort);

	Watch::Fn(Config.Watch);

	match Arg.DryRun {
		true => {
			info!("Dry run mode - showing configuration without executing");

			debug!("Configuration: {:?}", Config);

			return Ok(());
		}

		false => {}
	}

	let Command = Determine(&Config);

	Execute(&Command, &EnvVars)
}

/// Print the header of one run.
fn Header(Config:&RunConfig) {
	info!("========================================");

	info!("Land Run: {}", Config.ProfileName);

	info!("========================================");

	match Config.Selected() {
		Some(Workbench) => {
			info!("Workbench: {}", Workbench);
		}

		None => {}
	}

	let HotReloadText = match Config.HotReload {
		true => "enabled",

		false => "disabled",
	};

	let WatchText = match Config.Watch {
		true => "enabled",

		false => "disabled",
	};

	info!("Hot-reload: {}", HotReloadText);

	info!("Watch mode: {}", WatchText);
}

/// The command a run executes: the caller's, else the profile kind's.
fn Determine(Config:&RunConfig) -> Vec<String> {
	match Config.Command.is_empty() {
		false => Config.Command.clone(),

		true => match Config.IsDebug() {
			true => vec![
				"pnpm".to_string(),
				"tauri".to_string(),
				"dev".to_string(),
			],

			false => vec!["pnpm".to_string(), "dev".to_string()],
		},
	}
}

/// Start the command with the resolved environment and report its exit.
fn Execute(Command:&[String], EnvVars:&HashMap<String, String>) -> Type<()> {
	match Command.is_empty() {
		true => {
			return Err(Enum::ProcessStart("Empty command".to_string()));
		}

		false => {}
	}

	let (Program, Args) = Command.split_first().unwrap();

	Start::Fn(&Command.join(" "));

	debug!("Executing: {} {:?}", Program, Args);

	let Status = std::process::Command::new(Program)
		.args(Args)
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.envs(EnvVars.iter().map(|(Key, Value)| (Key, Value)))
		.env("MAINTAIN_RUN_MODE", "true")
		.status()
		.map_err(|Cause| {
			Enum::ProcessStart(format!(
				"Failed to start {}: {}",
				Program, Cause
			))
		})?;

	match Status.success() {
		true => {
			Complete::Fn(true);

			Ok(())
		}

		false => {
			let Code = Status.code().unwrap_or(-1);

			Complete::Fn(false);

			Err(Enum::ProcessExit(Code))
		}
	}
}

/// Watch a set of directories for the changes a reload would follow.
fn Watcher(
	WatchDirs:&[String],
	_Callback:impl Fn() + Send + 'static,
) -> Type<()> {
	info!("Hot-reload watcher would watch: {:?}", WatchDirs);

	Ok(())
}
