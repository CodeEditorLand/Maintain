//! # Runtime::Command::Pipe: run a program with text on standard input
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], CWD:&Path, Input:&str) -> Type<Struct>`:
//!   spawn `Program` with `Args` in `CWD`, write `Input` to its standard input
//!   and close the pipe, then wait and return the exit code and both captured
//!   streams.
//! - Delegates spawn, `Stdin::Bytes(Input)` writing, closing the pipe after the
//!   bytes, whole-stream capture, tree kill on drop and reap to
//!   `Hosted::Process::Run::Block` with the resolved executable, verbatim
//!   argument list, working directory and optional shell `PATH` override.
//! - `MUST` keep the legacy result shape: `Code` is the exit code (`-1` when
//!   the child died by signal), a non-zero exit is still `Ok`, spawn or wait
//!   failures are `Enum::Command` naming the resolved program, and a stdin
//!   write failure is `Enum::IO`.
//! - `MUST` keep unbounded capture semantics with `OutputLimit: usize::MAX`;
//!   invalid UTF-8 is decoded lossily instead of aborting the stream read.
//! - Refuses a shell: arguments are a list.
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's directory
//!   (mechanism: `Resolve::Fn::Fn` and `Shell::Environment::Path::Fn`).
//!
//! ## Limits
//!
//! - Does not stream output; both streams are buffered whole after exit.
//! - Does not bound `Input` or output size.
//! - Does not enforce a deadline; a child that never exits blocks the call.

/// Run a program with `Input` on standard input and capture the result.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or waited for,
/// and `Enum::IO` when writing to standard input fails.
pub fn Fn(
	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Input: &str,
) -> ErrorResultType<CommandOutputRow> {
	let Resolved = crate::Command::Resolve::Fn::Fn(Program);

	let mut Specification = Hosted::Process::Specification::Specification::New(&Resolved)
		.With_Arguments(Args.iter().copied())
		.With_WorkingDirectory(CWD)
		.With_OutputLimit(usize::MAX);

	Specification.Stdin =
		Hosted::Process::Stdin::Stdin::Bytes(Input.as_bytes().to_vec());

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

	if let Some(Message) = Outcome.InputError {
		return Err(RuntimeErrorEnum::IO(std::io::Error::other(Message)));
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
