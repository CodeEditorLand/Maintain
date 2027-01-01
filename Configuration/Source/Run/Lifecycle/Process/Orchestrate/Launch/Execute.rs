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
//! - Console-owning children are started, inherited on stdio and supervised
//!   through the Maintain Runtime command-stream owner
//!   (`Runtime::Command::Stream::{Fn, Supervised}`); this leaf constructs no
//!   raw process command.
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
	Command: &[String],

	EnvironmentVariables: &BBTreeMap<String, String>,

	Reload: Option<&Generation>,
) -> RunErrorResultType<()> {
	let Some((Program, Args)) = Command.split_first() else {
		return Err(RunErrorRunError::ProcessStart(
			"Empty command".to_string(),
		));
	};

	Start::Fn(&Command.join(" "));

	// Resolve a bare name with the host's executable suffixes (Windows
	// `pnpm.cmd`) and carry the resolved POSIX shell's directory on `PATH`, so
	// the package scripts the dev command starts can find `sh`.
	let Resolved = ::Runtime::Command::Resolve::Fn::Fn(Program);

	// Console-owning children run through the Maintain Runtime command-stream
	// owner: it resolves the program, inherits stdio, adds the shell PATH and
	// restarts the child on a debounced generation change through
	// Runtime::Command::Supervise. No raw process construction remains here.
	let Args_Text: Vec<&str> = Args.iter().map(String::as_str).collect();

	let mut Environment_Pairs: Vec<(&str, &str)> = EnvironmentVariables
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	Environment_Pairs.push(("MAINTAIN_RUN_MODE", "true"));

	let Working = std::env::current_dir()
		.unwrap_or_else(|_| std::path::PathBuf::from("."));

	let Code = match Reload {
		Some(Generation) => {
			let Policy = ::Runtime::Command::Supervise::Policy::Fn();

			::Runtime::Command::Stream::Supervised(
				Program.as_str(),
				&Args_Text,
				&Working,
				&Environment_Pairs,
				&**Generation,
				&Policy,
			)
		},

		None => {
			::Runtime::Command::Stream::Fn(
				Program.as_str(),
				&Args_Text,
				&Working,
				&Environment_Pairs,
			)
		},
	}
	.map_err(|Cause| {
		let Detail = match &Cause {
			::Generator::Runtime::Error::RuntimeErrorEnum::Command(Message) => {
				Message
					.strip_prefix(&format!("{Resolved}: "))
					.unwrap_or(Message)
					.to_string()
			},

			_ => Cause.to_string(),
		};

		RunErrorRunError::ProcessStart(format!(
			"Failed to start {}: {}",
			Resolved, Detail
		))
	})?;

	match Code == 0 {
		true => {
			Complete::Fn(true);

			Ok(())
		},

		false => {
			Complete::Fn(false);

			Err(RunErrorRunError::ProcessExit(Code))
		},
	}
}

use bbtree::unsync::BBTreeMap;
use ::RunError::{Result::RunErrorResultType, RunErrorRunError};
use ::RunLog::Line::{Complete, Start};
use ::RunWatcher::Generation;
