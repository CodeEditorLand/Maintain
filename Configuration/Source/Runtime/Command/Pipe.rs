//! # Runtime::Command::Pipe: run a program with text on standard input
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], Cwd:&Path, Input:&str) -> Type<Struct>`:
//!   spawn `Program` with `Args` in `Cwd`, write `Input` to its standard input
//!   and close the pipe, then wait and return the exit code and both captured
//!   streams.
//! - `MUST` close standard input after writing `Input` so the child sees end of
//!   input (mechanism: `Child.stdin.take()` drops the handle at the end of its
//!   arm).
//! - `MUST` capture stdout and stderr whole as UTF-8 with lossy replacement
//!   (mechanism: `wait_with_output()` and `String::from_utf8_lossy`).
//! - `MUST` return `Err(Enum::Command)` only when the program cannot be
//!   spawned; a non-zero exit is returned as `Code` (mechanism: `map_err` on
//!   `spawn`, `Result` and `Output::Struct`).
//! - `MUST` propagate an I/O failure while writing input or waiting as
//!   `Enum::IO` (mechanism: `?` and `#[from] io::Error`).
//! - Refuses a shell: arguments are a list (mechanism:
//!   `std::process::Command::args`).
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
/// Returns `Enum::Command` when the program cannot be started, and `Enum::IO`
/// when writing to standard input or waiting for the child fails.
pub fn Fn(Program:&str, Args:&[&str], Cwd:&Path, Input:&str) -> Type<Struct> {

	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	if crate::Runtime::Shell::Resolve::Present::Fn() {
		Command.env("PATH", crate::Runtime::Shell::Environment::Path::Fn(&[]));
	}

	let mut Child = Command
		.spawn()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	match Child.stdin.take() {
		Some(mut Stdin) => {
			Stdin.write_all(Input.as_bytes())?;
		},

		None => {},
	}

	let Done = Child.wait_with_output()?;

	Ok(Struct {
		Code:Done.status.code().unwrap_or(-1),

		Stderr:String::from_utf8_lossy(&Done.stderr).into_owned(),

		Stdout:String::from_utf8_lossy(&Done.stdout).into_owned(),
	})
}

use std::{io::Write, path::Path, process::Stdio};

use crate::Runtime::{
	Command::Output::Struct,
	Error::{Enum, Result::Type},
};
