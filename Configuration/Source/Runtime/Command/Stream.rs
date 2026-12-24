//! # Runtime::Command::Stream: run a program that owns the console
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], Cwd:&Path, Environment:&[(&str, &str)]) ->
//!   Type<i32>`: start `Program` with `Args` in `Cwd` and `Environment` added
//!   to the child environment, inherit standard input, stdout and stderr, wait,
//!   and return the exit code.
//! - `MUST` return `Err(Enum::Command)` when the program cannot be started or
//!   waited on; a non-zero exit is returned as `Ok(Code)` (mechanism: `map_err`
//!   on `.status()`, `Result` and `i32`).
//! - `MUST` leave stdout and stderr inherited so the child owns the console
//!   (mechanism: `Stdio::inherit()`).
//! - `MUST` pass `Environment` as explicit pairs (mechanism: `Command::envs`).
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's
//!   directory, over any `PATH` pair in `Environment` (mechanism:
//!   `Resolve::Fn::Fn`, `Shell::Environment::Path::Fn` and
//!   `Shell::Environment::Path_Value::Fn`).
//!
//! ## Limits
//!
//! - Does not clear or replace the parent environment; supplied pairs are added
//!   or overridden on top of it.
//! - Does not capture output or accept standard input from the caller; standard
//!   input is inherited.
//! - Does not enforce a deadline.

/// Run a program that owns the console, and return its exit code.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or waited on.
pub fn Fn(
	Program:&str,

	Args:&[&str],

	Cwd:&Path,

	Environment:&[(&str, &str)],
) -> Type<i32> {
	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let Explicit = Environment
		.iter()
		.find(|Pair| Pair.0.eq_ignore_ascii_case("PATH"))
		.map(|Pair| Pair.1);

	let Path = match Explicit {
		Some(Base) => {
			Some(crate::Runtime::Shell::Environment::Path_Value::Fn(Base, &[]))
		},

		None => {
			match crate::Runtime::Shell::Resolve::Present::Fn() {
				true => {
					Some(crate::Runtime::Shell::Environment::Path::Fn(&[]))
				},

				false => None,
			}
		},
	};

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.current_dir(Cwd)
		.envs(Environment.iter().copied())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit());

	if let Some(Path) = &Path {
		Command.env("PATH", Path);
	}

	let Status = Command
		.status()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	Ok(Status.code().unwrap_or(-1))
}

use std::{path::Path, process::Stdio};

use crate::Runtime::Error::{Enum, Result::Type};
