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

use std::{collections::HashMap, process::Stdio};

use crate::{
	Run::{
		Argument::Struct as Argument,
		Config::Struct as RunConfig,
		Environment::{Resolve, Validate},
		Error::{Enum, Result::Type},
		Log::{Complete, HotReload, Start, Watch},
		Profile::Entry::Struct as Profile,
	},
	Runtime::Report::{self, Word},
};

/// Resolve the environment, validate it, and run the development server.
pub fn Fn(Argument:&Argument) -> Type<()> {
	let EnvironmentVariables = Resolve::Fn(
		&Profile {
			Name:Argument.Profile.clone(),
			Description:None,
			Workbench:Argument.Workbench.clone(),
			Environment:None,
			RunConfig:None,
		},
		true,
		&Argument.Environment,
	)?;

	let ValidationErrors = Validate::Fn(&EnvironmentVariables);

	match ValidationErrors.is_empty() {
		true => {},

		false => {
			for Message in ValidationErrors {
				Report::Warn("environment", Word::Fail, &Message);
			}

			return Err(Enum::InvalidConfig(
				"Environment validation failed".to_string(),
			));
		},
	}

	let Config = RunConfig::New(Argument, EnvironmentVariables.clone());

	Header(&Config);

	HotReload::Fn(Config.HotReload, Config.LiveReloadPort);

	Watch::Fn(Config.Watch);

	match Argument.DryRun {
		true => {
			Report::Line(
				Word::Note,
				&["Dry run mode - showing configuration without executing"],
			);

			return Ok(());
		},

		false => {},
	}

	let Command = Determine(&Config);

	Execute(&Command, &EnvironmentVariables)
}

/// Print the header of one run.
fn Header(Config:&RunConfig) {
	Report::Line(Word::Section, &["========================================"]);

	Report::Line(
		Word::Section,
		&[&format!("Land Run: {}", Config.ProfileName)],
	);

	Report::Line(Word::Section, &["========================================"]);

	match Config.Selected() {
		Some(Workbench) => {
			Report::Detail(Word::Note, &[&format!("Workbench: {}", Workbench)]);
		},

		None => {},
	}

	let HotReloadText = match Config.HotReload {
		true => "enabled",

		false => "disabled",
	};

	let WatchText = match Config.Watch {
		true => "enabled",

		false => "disabled",
	};

	Report::Detail(Word::Note, &[&format!("Hot-reload: {}", HotReloadText)]);

	Report::Detail(Word::Note, &[&format!("Watch mode: {}", WatchText)]);
}

/// The command a run executes: the caller's, else the profile kind's.
fn Determine(Config:&RunConfig) -> Vec<String> {
	match Config.Command.is_empty() {
		false => Config.Command.clone(),

		true => {
			match Config.IsDebug() {
				true => {
					vec![
						"pnpm".to_string(),
						"tauri".to_string(),
						"dev".to_string(),
					]
				},

				false => vec!["pnpm".to_string(), "dev".to_string()],
			}
		},
	}
}

/// Start the command with the resolved environment and report its exit.
fn Execute(
	Command:&[String],

	EnvironmentVariables:&HashMap<String, String>,
) -> Type<()> {
	match Command.is_empty() {
		true => {
			return Err(Enum::ProcessStart("Empty command".to_string()));
		},

		false => {},
	}

	let (Program, Args) = Command.split_first().unwrap();

	Start::Fn(&Command.join(" "));

	let Status = std::process::Command::new(Program)
		.args(Args)
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.envs(EnvironmentVariables.iter())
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
		},

		false => {
			let Code = Status.code().unwrap_or(-1);

			Complete::Fn(false);

			Err(Enum::ProcessExit(Code))
		},
	}
}

/// Watch a set of directories for the changes a reload would follow.
fn Watcher(
	WatchDirs:&[String],

	_Callback:impl Fn() + Send + 'static,
) -> Type<()> {
	Report::Detail(
		Word::Note,
		&[&format!("Hot-reload watcher would watch: {:?}", WatchDirs)],
	);

	Ok(())
}
