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
//!   waited on; a non-zero exit is returned as `Ok(Code)` (mechanism:
//!   `Hosted::Process::Run::Block` / `Spawn::Live` `Result` and `i32`).
//! - `MUST` leave stdout and stderr inherited so the child owns the console
//!   (mechanism: `Hosted::Process::Output::Output::Inherit`).
//! - `MUST` pass `Environment` as explicit pairs (mechanism:
//!   `Hosted::Process::Specification::Specification::With_Environment`).
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's
//!   directory, over any `PATH` pair in `Environment` (mechanism:
//!   `Resolve::Fn::Fn`, `Shell::Environment::Path::Fn` and
//!   `Shell::Environment::Path_Value::Fn`).
//! - `MUST` build every supervised replacement with the same resolution and
//!   environment as the first child (mechanism: `Prepare` called by `Spawn`).
//! - `Measured(Stage, Owner, Program, Args, CWD, Environment) -> Type<i32>`:
//!   the same console-owning child as `Fn`, wrapped in
//!   `Hosted::Stage::Measure_Child` with the child usage from
//!   `Hosted::Process::Outcome::Outcome::Usage`, then recorded through the Maintain
//!   `Generator::Stage::Record` bridge. Telemetry is best-effort observation
//!   and never changes the exit code or error.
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

/// Build one console-owning command specification with the resolved program
/// and host PATH.
fn Prepare(
	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Environment: &[(&str, &str)],
) -> (String, Hosted::Process::Specification::Specification) {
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

	let mut Extra: Vec<(String, String)> = Environment
		.iter()
		.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
		.collect();

	if let Some(Path) = &Path {
		Extra.push((String::from("PATH"), Path.clone()));
	}

	let Specification = Hosted::Process::Specification::Specification::New(Resolved.as_str())
		.With_Arguments(Args.iter().map(|Each| Each.to_string()))
		.With_WorkingDirectory(CWD.to_path_buf())
		.With_Environment(Extra)
		.With_Stdin(Hosted::Process::Stdin::Stdin::Inherit)
		.With_Stdout(Hosted::Process::Output::Output::Inherit)
		.With_Stderr(Hosted::Process::Output::Output::Inherit);

	(Resolved, Specification)
}

/// Run a program that owns the console, and return its exit code.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or waited on.
pub fn Fn(
	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Environment: &[(&str, &str)],
) -> ErrorResultType<i32> {
	Run_Child(Program, Args, CWD, Environment).map(|(Code, _Usage)| Code)
}

/// Run one console-owning child and return its exit code plus the child usage
/// the shared platform owner exposes.
fn Run_Child(
	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Environment: &[(&str, &str)],
) -> ErrorResultType<(i32, Hosted::Platform::Process::Usage::Struct::Struct)> {
	let (Resolved, Specification) = Prepare(Program, Args, CWD, Environment);

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Cause| {
			RuntimeErrorEnum::Command(format!("{}: {}", Resolved, Cause))
		})?;

	Ok((Outcome.ExitCode.unwrap_or(-1), Outcome.Usage))
}

/// Run a console-owning child, record one stage row with wall, CPU and child
/// peak working set, and return its exit code unchanged.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started or waited on.
pub fn Measured(
	Stage: &str,

	Owner: &str,

	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Environment: &[(&str, &str)],
) -> ErrorResultType<i32> {
	let (Outcome, Measured) = Hosted::Stage::Measure_Child(|| {
		match Run_Child(Program, Args, CWD, Environment) {
			Ok((Code, Usage)) => (Ok(Code), Usage),

			Err(Why) => {
				(Err(Why), Hosted::Platform::Process::Usage::Struct::Struct::default())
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
	Program: &str,

	Args: &[&str],

	CWD: &Path,

	Environment: &[(&str, &str)],

	Generation: &AtomicU64,

	Policy: &crate::Command::Supervise::Policy::SupervisePolicy,
) -> ErrorResultType<i32> {
	let ProgramOwned = Program.to_string();

	let ArgsOwned: Vec<String> = M!(Texted_List(Args));

	let CWDOwned = CWD.to_path_buf();

	let EnvironmentOwned: Vec<(String, String)> =
		M!(Mapped(Environment, |(Key, Value)| {
			(Key.to_string(), Value.to_string())
		}));

	let Resolved = crate::Command::Resolve::Fn::Fn(Program);

	let mut Spawn =
		move || -> Result<Hosted::Process::Child::Child, Hosted::Process::Error::Error> {
			let Args: Vec<&str> =
				ArgsOwned.iter().map(|Each| Each.as_str()).collect();

			let Environment: Vec<(&str, &str)> = EnvironmentOwned
				.iter()
				.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
				.collect();

			let (_, Specification) =
				Prepare(&ProgramOwned, &Args, &CWDOwned, &Environment);

			Hosted::Process::Spawn::Live(
				&Specification,
				Hosted::Platform::Process::Ownership::Policy::Enum::Owned,
				None,
			)
		};

	let Outcome = crate::Command::Supervise::Fn(&mut Spawn, Generation, Policy)
		.map_err(|Cause| {
			RuntimeErrorEnum::Command(format!("{}: {}", Resolved, Cause))
		})?;

	Ok(Outcome.ExitCode.unwrap_or(-1))
}

use std::{path::Path, sync::atomic::AtomicU64};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
