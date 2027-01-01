//! # Update::Inventory::Verify: run the policy's resolution check
//!
//! ## Contract
//!
//! - `Fn(Resolved, LandRoot, DryRun) -> Type<()>`: run
//!   `Resolved.Verify.Command` through the resolved POSIX shell's `-c` from
//!   `LandRoot` with `Resolved.Verify.Timeout`, print its stdout and stderr,
//!   and fail on a non-zero exit.
//! - `MUST` print a note and return `Ok(())` when the command is empty
//!   (mechanism: early return on `Resolved.Verify.Command.is_empty()`).
//! - `MUST NOT` run the command under `DryRun` (mechanism: prints the command
//!   and returns before `Command::Limit::Fn::Fn`).
//! - `MUST` run only the policy's command with the policy's timeout (mechanism:
//!   both fields are read from `Resolved.Verify`; the run goes through
//!   `Runtime::Command::Limit::Fn::Fn`).
//! - Refuses a non-zero exit as `Enum::Refused("verify exited <Code>")`
//!   (mechanism: `match Done.Code`).
//! - Refuses a timeout or spawn failure (mechanism: `Command::Limit::Fn::Fn`
//!   returns `Type` and `?` propagates it).
//!
//! ## Limits
//!
//! - Does not invent a command, interpret the output or judge the result beyond
//!   the exit code.
//! - Does not bound a run beyond the policy's timeout.

/// Run the policy's resolution check, or report that there is none.
pub fn Fn(
	Resolved: &crate::Policy::MaintainPolicy,

	LandRoot: &Path,

	DryRun: bool,
) -> ErrorResultType<()> {
	if Resolved.Verify.Command.is_empty() {
		println!("\tnote\tno verify command in the policy");

		return Ok(());
	}

	println!("\t$ {}", Resolved.Verify.Command);

	if DryRun {
		return Ok(());
	}

	let Shell = ::Runtime::Shell::Resolve::Program::Fn();

	let Done = Command::Limit::Fn::Fn(
		&Shell,
		&["-c", Resolved.Verify.Command.as_str()],
		LandRoot,
		Resolved.Verify.Timeout,
	)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(RuntimeErrorEnum::Refused(format!("verify exited {}", Code)))
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command;
