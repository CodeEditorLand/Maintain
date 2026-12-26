//! # Run::Lifecycle::Process::Orchestrate::Launch::Execute: Start the command with the resolved environment and report its exit.

/// Start the command with the resolved environment and report its exit.
///
/// # Errors
///
/// Returns `Enum::ProcessStart` when the command is empty or cannot be spawned,
/// and `Enum::ProcessExit` with the code when it exits non-zero.
pub(crate) fn Fn(
	Command:&[String],

	EnvironmentVariables:&HashMap<String, String>,
) -> Type<()> {

	let Some((Program, Args)) = Command.split_first() else {
		return Err(Enum::ProcessStart("Empty command".to_string()));
	};

	Start::Fn(&Command.join(" "));

	// Resolve a bare name with the host's executable suffixes (Windows
	// `pnpm.cmd`) and carry the resolved POSIX shell's directory on `PATH`, so
	// the package scripts the dev command starts can find `sh`.
	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.envs(EnvironmentVariables.iter())
		.env("MAINTAIN_RUN_MODE", "true");

	if crate::Runtime::Shell::Resolve::Present::Fn() {
		Command.env("PATH", crate::Runtime::Shell::Environment::Path::Fn(&[]));
	}

	let Status = Command.status().map_err(|Cause| {
		Enum::ProcessStart(format!("Failed to start {}: {}", Resolved, Cause))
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

use std::{collections::HashMap, process::Stdio};

use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Run::{
		Entry::Error::{Enum, Result::Type},
		Lifecycle::Log::{
			Line::{Complete, Start},
			Status::{HotReload, Watch},
		},
		Setup::{
			Argument::Struct as Argument,
			Config::Struct as RunConfig,
			Profile::Model::Entry::Struct as Profile,
		},
		Values::Environment::Merge::{Resolve, Validate},
	},
	Runtime::Report,
};
