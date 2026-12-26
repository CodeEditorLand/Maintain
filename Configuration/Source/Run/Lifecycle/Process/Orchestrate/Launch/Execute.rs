//! # Run::Lifecycle::Process::Orchestrate::Launch::Execute: Start the command with the resolved environment and report its exit.
//!
//! ## Contract
//!
//! - `Fn(Command, EnvironmentVariables, Reload) -> Type<()>`: start the
//!   development command with the resolved environment, inheriting the console,
//!   and report its exit.
//! - `MUST` supervise the child when `Reload` is `Some`: stop the old child and
//!   restart it on the debounced watcher generation through
//!   `Runtime::Command::Supervise::Fn` (mechanism: the `Some` arm below).
//! - `MUST` keep the plain spawn-and-wait when `Reload` is `None` (mechanism:
//!   the `None` arm below).
//!
//! ## Limits
//!
//! - Kills only the direct child on restart; a grandchild is not enumerated.
//! - Does not retry a crash: a child that exits on its own is reported with its
//!   exit code.

/// Start the command with the resolved environment and report its exit.
///
/// # Errors
///
/// Returns `Enum::ProcessStart` when the command is empty or cannot be spawned,
/// and `Enum::ProcessExit` with the code when it exits non-zero.
pub(crate) fn Fn(
	Command:&[String],

	EnvironmentVariables:&HashMap<String, String>,

	Reload:Option<&Generation>,
) -> Type<()> {
	let Some((Program, Args)) = Command.split_first() else {
		return Err(Enum::ProcessStart("Empty command".to_string()));
	};

	Start::Fn(&Command.join(" "));

	// Resolve a bare name with the host's executable suffixes (Windows
	// `pnpm.cmd`) and carry the resolved POSIX shell's directory on `PATH`, so
	// the package scripts the dev command starts can find `sh`.
	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let ProgramOwned = Resolved.clone();

	let ArgsOwned:Vec<String> = Args.to_vec();

	let EnvironmentOwned:HashMap<String, String> = EnvironmentVariables.clone();

	let mut Spawn = move || -> std::io::Result<std::process::Child> {
		let mut Command = std::process::Command::new(&ProgramOwned);

		Command
			.args(&ArgsOwned)
			.stdin(Stdio::inherit())
			.stdout(Stdio::inherit())
			.stderr(Stdio::inherit())
			.envs(EnvironmentOwned.iter())
			.env("MAINTAIN_RUN_MODE", "true");

		if crate::Runtime::Shell::Resolve::Present::Fn() {
			Command
				.env("PATH", crate::Runtime::Shell::Environment::Path::Fn(&[]));
		}

		Command.spawn()
	};

	let Status = match Reload {
		Some(Generation) => {
			let Policy = crate::Runtime::Command::Supervise::Policy::Fn();

			crate::Runtime::Command::Supervise::Fn(
				&mut Spawn,
				Generation.as_ref(),
				&Policy,
			)
			.map_err(|Cause| {
				Enum::ProcessStart(format!(
					"Failed to start {}: {}",
					Resolved, Cause
				))
			})?
		},

		None => {
			let mut Child = Spawn().map_err(|Cause| {
				Enum::ProcessStart(format!(
					"Failed to start {}: {}",
					Resolved, Cause
				))
			})?;

			Child.wait().map_err(|Cause| {
				Enum::ProcessStart(format!(
					"Failed to start {}: {}",
					Resolved, Cause
				))
			})?
		},
	};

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

use std::{collections::HashMap, process::Stdio};

use crate::Run::{
	Entry::Error::{Enum, Result::Type},
	Lifecycle::{
		Log::Line::{Complete, Start},
		Process::Orchestrate::Launch::Watcher::Generation,
	},
};
