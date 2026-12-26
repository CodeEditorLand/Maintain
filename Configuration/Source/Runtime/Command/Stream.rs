//! # Runtime::Command::Stream: run a program that owns the console
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], Cwd:&Path, Environment:&[(&str, &str)]) ->
//!   Type<i32>`: start `Program` with `Args` in `Cwd` and `Environment` added
//!   to the child environment, inherit standard input, stdout and stderr, wait,
//!   and return the exit code.
//! - `Supervised(Program, Args, Cwd, Environment, Generation, Policy) ->
//!   Type<i32>`: the same child, restarted on a debounced `Generation` change
//!   through `Runtime::Command::Supervise::Fn`, returning the exit code of the
//!   child that finally exits on its own.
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
//! - `MUST` build every supervised replacement with the same resolution and
//!   environment as the first child (mechanism: `Prepare` called by `Spawn`).
//!
//! ## Limits
//!
//! - Does not clear or replace the parent environment; supplied pairs are added
//!   or overridden on top of it.
//! - Does not capture output or accept standard input from the caller; standard
//!   input is inherited.
//! - Does not enforce a deadline.
//! - A supervised child is restarted only when its `Generation` advances; a
//!   crash is returned as the exit code rather than retried.

/// Build one console-owning command with the resolved program and host PATH.
fn Prepare(
	Program:&str,

	Args:&[&str],

	Cwd:&Path,

	Environment:&[(&str, &str)],
) -> (String, std::process::Command) {
	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let Path = match Environment
		.iter()
		.find(|Pair| Pair.0.eq_ignore_ascii_case("PATH"))
		.map(|Pair| Pair.1)
	{
		Some(Base) => {
			Some(crate::Runtime::Shell::Environment::Path_Value::Fn(Base, &[]))
		},

		None => {
			match crate::Runtime::Shell::Resolve::Present::Fn() {
				true => Some(crate::Runtime::Shell::Environment::Path::Fn(&[])),

				false => None,
			}
		},
	};

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.current_dir(Cwd)
		.envs(Environment.iter().copied())
		.stdin(Stdio::inherit())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit());

	if let Some(Path) = &Path {
		Command.env("PATH", Path);
	}

	(Resolved, Command)
}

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
	let (Resolved, mut Command) = Prepare(Program, Args, Cwd, Environment);

	let Status = Command
		.status()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	Ok(Status.code().unwrap_or(-1))
}

/// Run a program that owns the console and restart it when `Generation`
/// advances, returning the final child's exit code.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or waited on.
pub fn Supervised(
	Program:&str,

	Args:&[&str],

	Cwd:&Path,

	Environment:&[(&str, &str)],

	Generation:&AtomicU64,

	Policy:&crate::Runtime::Command::Supervise::Policy::Struct,
) -> Type<i32> {
	let ProgramOwned = Program.to_string();

	let ArgsOwned:Vec<String> =
		Args.iter().map(|Each| Each.to_string()).collect();

	let CwdOwned = Cwd.to_path_buf();

	let EnvironmentOwned:Vec<(String, String)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
		.collect();

	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let mut Spawn = move || -> std::io::Result<std::process::Child> {
		let Args:Vec<&str> =
			ArgsOwned.iter().map(|Each| Each.as_str()).collect();

		let Environment:Vec<(&str, &str)> = EnvironmentOwned
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		let (_, mut Command) =
			Prepare(&ProgramOwned, &Args, &CwdOwned, &Environment);

		Command.spawn()
	};

	let Status =
		crate::Runtime::Command::Supervise::Fn(&mut Spawn, Generation, Policy)
			.map_err(|Cause| {
				Enum::Command(format!("{}: {}", Resolved, Cause))
			})?;

	Ok(Status.code().unwrap_or(-1))
}

use std::{path::Path, process::Stdio, sync::atomic::AtomicU64};

use crate::Runtime::Error::{Enum, Result::Type};
