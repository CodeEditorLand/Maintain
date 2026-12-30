//! # Runtime::Command::Stream: run a program that owns the console
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], CWD:&Path, Environment:&[(&str, &str)]) ->
//!   Type<i32>`: start `Program` with `Args` in `CWD` and `Environment` added
//!   to the child environment, inherit standard input, stdout and stderr, wait,
//!   and return the exit code.
//! - `Supervised(Program, Args, CWD, Environment, Generation, Policy) ->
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
//! - `Measured(Stage, Owner, Program, Args, CWD, Environment) -> Type<i32>`:
//!   the same console-owning child as `Fn`, wrapped in
//!   `Hosted::Stage::Measure_Child` with the child usage returned by
//!   `Hosted::Platform::Process::Usage::Wait_Child`, then recorded through the
//!   Maintain `Generator::Stage::Record` bridge. Telemetry is best-effort
//!   observation and never changes the exit code or error.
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

	CWD:&Path,

	Environment:&[(&str, &str)],
) -> (String, std::process::Command) {
	let Resolved = crate::Command::Resolve::Fn::Fn(Program);

	let Path = match Environment
		.iter()
		.find(|Pair| Pair.0.eq_ignore_ascii_case("PATH"))
		.map(|Pair| Pair.1)
	{
		Some(Base) => {
			Some(crate::Shell::Environment::Path_Value::Fn(Base, &[]))
		},

		None => {
			match crate::Shell::Resolve::Present::Fn() {
				true => Some(crate::Shell::Environment::Path::Fn(&[])),

				false => None,
			}
		},
	};

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.current_dir(CWD)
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

	CWD:&Path,

	Environment:&[(&str, &str)],
) -> Type<i32> {
	Run_Child(Program, Args, CWD, Environment).map(|(Code, _Usage)| Code)
}

/// Run one console-owning child and return its exit code plus the child usage
/// the shared platform owner exposes.
fn Run_Child(
	Program:&str,

	Args:&[&str],

	CWD:&Path,

	Environment:&[(&str, &str)],
) -> Type<(i32, Hosted::Platform::Process::Usage::Usage)> {
	let (Resolved, mut Command) = Prepare(Program, Args, CWD, Environment);

	let mut Child = Command
		.spawn()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	let (Status, Usage) = Hosted::Platform::Process::Usage::Wait_Child(
		&mut Child,
	)
	.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	Ok((Status.code().unwrap_or(-1), Usage))
}

/// Run a console-owning child, record one stage row with wall, CPU and child
/// peak working set, and return its exit code unchanged.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or waited on.
pub fn Measured(
	Stage:&str,

	Owner:&str,

	Program:&str,

	Args:&[&str],

	CWD:&Path,

	Environment:&[(&str, &str)],
) -> Type<i32> {
	let (Outcome, Measured) = Hosted::Stage::Measure_Child(|| {
		match Run_Child(Program, Args, CWD, Environment) {
			Ok((Code, Usage)) => (Ok(Code), Usage),

			Err(Why) => {
				(Err(Why), Hosted::Platform::Process::Usage::Usage::default())
			},
		}
	});

	let Detail = match &Outcome {
		Ok(Code) if *Code == 0 => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Changed(true)
		},

		Ok(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Success(false)
		},
	};

	let _ = ::Generator::Stage::Record(Stage, Owner, Measured, Detail);

	Outcome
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

	CWD:&Path,

	Environment:&[(&str, &str)],

	Generation:&AtomicU64,

	Policy:&crate::Command::Supervise::Policy::Struct,
) -> Type<i32> {
	let ProgramOwned = Program.to_string();

	let ArgsOwned:Vec<String> = M!(Texted_List(Args));

	let CWDOwned = CWD.to_path_buf();

	let EnvironmentOwned:Vec<(String, String)> =
		M!(Mapped(Environment, |(Key, Value)| {
			(Key.to_string(), Value.to_string())
		}));

	let Resolved = crate::Command::Resolve::Fn::Fn(Program);

	let mut Spawn = move || -> std::io::Result<std::process::Child> {
		let Args:Vec<&str> =
			ArgsOwned.iter().map(|Each| Each.as_str()).collect();

		let Environment:Vec<(&str, &str)> = EnvironmentOwned
			.iter()
			.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
			.collect();

		let (_, mut Command) =
			Prepare(&ProgramOwned, &Args, &CWDOwned, &Environment);

		Command.spawn()
	};

	let Status = crate::Command::Supervise::Fn(&mut Spawn, Generation, Policy)
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	Ok(Status.code().unwrap_or(-1))
}

use std::{path::Path, process::Stdio, sync::atomic::AtomicU64};

use ::Generator::Runtime::Error::{Enum, Result::Type};
