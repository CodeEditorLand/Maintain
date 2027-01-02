//! # Runtime::Command::Run: run a program and capture its result
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], CWD:&Path) -> Type<Struct>`: spawn
//!   `Program` with `Args` in `CWD`, close standard input, wait, and return the
//!   exit code and captured stdout and stderr.
//! - Delegates spawn, null stdin, whole-stream capture, tree kill on drop and
//!   reap to `Hosted::Process::Run::Block` with the resolved executable,
//!   verbatim argument list, working directory, null stdin and optional shell
//!   `PATH` override.
//! - `MUST` keep the legacy result shape: `Code` is the exit code (`-1` when
//!   the child died by signal), a non-zero exit is still `Ok`, and only spawn
//!   or wait failures are `Enum::Command` naming the resolved program.
//! - `MUST` keep unbounded capture semantics with `OutputLimit: usize::MAX`;
//!   invalid UTF-8 is decoded lossily instead of aborting the stream read.
//! - Refuses a shell: arguments are a list.
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's directory
//!   (mechanism: `Resolve::Fn::Fn` and `Shell::Environment::Path::Fn`).
//!
//! ## Limits
//!
//! - Does not stream output; both streams are captured whole after the child
//!   exits.
//! - Does not enforce a deadline; a child that never exits blocks the call.
//! - Does not distinguish a signalled process from exit code `-1`.

/// Run a program to completion and capture its exit code and streams.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or its output
/// cannot be collected.
pub fn Fn(
	Program: &str,

	Args: &[&str],

	CWD: &Path,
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

	Ok(CommandOutputRow {
		Code: Outcome.ExitCode.unwrap_or(-1),

		Stderr: Outcome.Stderr.Text(),

		Stdout: Outcome.Stdout.Text(),
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Command::Output::CommandOutputRow;
