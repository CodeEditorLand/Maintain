//! # Runtime::Command::Limit::Fn: run a program under a deadline and capture its result
//!
//! ## Contract
//!
//! - Delegates spawn, concurrent bounded capture, the total deadline, tree kill
//!   and reap to `Hosted::Process::Run::Block` with the same resolved
//!   executable, verbatim argument list, working directory, null stdin,
//!   optional shell `PATH` override and zero-seconds-means-no-deadline rule.
//! - `MUST` keep the legacy result shape: `Code` is the exit code (`-1` when
//!   the child died by signal), a non-zero exit is still `Ok`, and only spawn,
//!   wait or timeout failures are `Enum::Command` naming the resolved program
//!   and `timed out after <Seconds>s`.
//! - `MUST` keep unbounded capture semantics with `OutputLimit: usize::MAX`;
//!   invalid UTF-8 is decoded lossily instead of aborting the stream read.
//!
//! ## Limits
//!
//! - The deadline now starts before spawn (the Hosted total timeout), so a slow
//!   spawn counts against `Seconds` instead of starting after spawn.

/// Run a program under a deadline and capture its exit code and streams.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started, when waiting
/// for it fails, or when the deadline expires.
pub fn Fn(
	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Seconds: u64,
) -> ErrorResultType<CommandOutputRow> {
	let Resolved = crate::Command::Resolve::Fn::Fn(Program);

	let mut Specification = Hosted::Process::Specification::Specification::New(&Resolved)
		.With_Arguments(Args.iter().copied())
		.With_WorkingDirectory(CWD)
		.With_OutputLimit(usize::MAX);

	Specification.Stdin = Hosted::Process::Stdin::Stdin::Null;

	if crate::Shell::Resolve::Present::Fn() {
		Specification.Environment.push((
			String::from("PATH"),
			crate::Shell::Environment::Path::Fn(&[]),
		));
	}

	if Seconds > 0 {
		Specification.Timeout = Some(std::time::Duration::from_secs(Seconds));
	}

	let Outcome = Hosted::Process::Run::Block(
		&Specification,
		&Hosted::Process::Cancellation::New(),
	)
	.map_err(|Why| {
		let Message = match Why {
			Hosted::Process::Error::Error::Spawn { Message, .. }
			| Hosted::Process::Error::Error::Wait { Message }
			| Hosted::Process::Error::Error::Runtime { Message } => Message,
		};

		RuntimeErrorEnum::Command(format!("{}: {}", Resolved, Message))
	})?;

	match Outcome.Status {
		Hosted::Process::Status::Status::Exited => {},

		Hosted::Process::Status::Status::TimedOut => {
			return Err(RuntimeErrorEnum::Command(format!(
				"{}: timed out after {}s",
				Resolved, Seconds
			)));
		},

		Hosted::Process::Status::Status::Cancelled => {
			return Err(RuntimeErrorEnum::Command(format!(
				"{}: cancelled",
				Resolved
			)));
		},
	}

	Ok(CommandOutputRow {
		Code: Outcome.ExitCode.unwrap_or(-1),
		Stderr: Outcome.Stderr.Text(),
		Stdout: Outcome.Stdout.Text(),
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Command::Output::CommandOutputRow;
