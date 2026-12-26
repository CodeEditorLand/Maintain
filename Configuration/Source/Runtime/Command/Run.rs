//! # Runtime::Command::Run: run a program and capture its result
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], Cwd:&Path) -> Type<Struct>`: spawn
//!   `Program` with `Args` in `Cwd`, close standard input, wait, and return the
//!   exit code and captured stdout and stderr.
//! - `MUST` close standard input (`Stdio::null()`) so the child cannot block on
//!   a prompt (mechanism: `.stdin(Stdio::null())`).
//! - `MUST` return `Err(Enum::Command)` only when the program cannot be started
//!   or its output cannot be collected; a non-zero exit is returned as `Code`
//!   (mechanism: `map_err` on `.output()`, `Result` and `Output::Struct`).
//! - `MUST` decode both streams as UTF-8 lossily (mechanism:
//!   `String::from_utf8_lossy`).
//! - Refuses a shell: arguments are a list (mechanism:
//!   `std::process::Command::args`).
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
pub fn Fn(Program:&str, Args:&[&str], Cwd:&Path) -> Type<Struct> {

	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let mut Command = std::process::Command::new(&Resolved);

	Command.args(Args).current_dir(Cwd).stdin(Stdio::null());

	if crate::Runtime::Shell::Resolve::Present::Fn() {
		Command.env("PATH", crate::Runtime::Shell::Environment::Path::Fn(&[]));
	}

	let Done = Command
		.output()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	Ok(Struct {
		Code:Done.status.code().unwrap_or(-1),

		Stderr:String::from_utf8_lossy(&Done.stderr).into_owned(),

		Stdout:String::from_utf8_lossy(&Done.stdout).into_owned(),
	})
}

use std::{path::Path, process::Stdio};

use crate::Runtime::{
	Command::Output::Struct,
	Error::{Enum, Result::Type},
};
