//! # Scenario::Runner::Execute::Process::ProcessLaunch: spawn one owned long-lived process and record its logs
//!
//! ## Contract
//!
//! - `Fn`: Spawns `program` as an owned process through
//!   `Adapter::Process::Owned::Spawn` with run-scoped stdout/stderr log files,
//!   registers it in `State.Owned` and returns the name/PID/log paths.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Process`; the parent module owns
//!   the shared contract.

/// Spawn one owned long-lived process and record its logs.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from(
			"dry run: process launch suppressed",
		));
	}

	let Program = Arg_Or(Step, Context, "program", "");

	if Program.is_empty() {
		return Error(String::from("process-launch needs a program"));
	}

	let Name = Arg_Or(Step, Context, "name", "scenario-process");

	let Arguments =
		Split_Arguments(&Arg_Or(Step, Context, "arguments", ""));

	let Working =
		Arg(Step, Context, "working_directory").map(PathBuf::from);

	let Grace = Millis(Step, Context, "timeout_ms", 250);

	let Environment = match Parse_Environment(&Arg_Or(
		Step,
		Context,
		"environment",
		"",
	)) {
		Ok(Entries) => Entries,

		Err(Text) => return Error(Text),
	};

	let Stdout_Log = match Log_Path(
		Step,
		Context,
		State,
		"stdout_log",
		&Name,
		"stdout.log",
	) {
		Ok(Path_Buf) => Path_Buf,

		Err(Text) => return Error(Text),
	};

	let Stderr_Log = match Log_Path(
		Step,
		Context,
		State,
		"stderr_log",
		&Name,
		"stderr.log",
	) {
		Ok(Path_Buf) => Path_Buf,

		Err(Text) => return Error(Text),
	};

	match Adapter::Process::Owned::Spawn(
		&Name,
		Path::new(&Program),
		&Arguments,
		Working.as_deref(),
		&Environment,
		Some(Stdout_Log.as_path()),
		Some(Stderr_Log.as_path()),
		Grace,
	) {
		Ok(Owned) => {
			let Detail = format!(
				"name={Name} pid={} stdoutLog={} stderrLog={}",
				Owned.PID(),
				Stdout_Log.display(),
				Stderr_Log.display()
			);

			State.Owned.push(Owned);

			Pass(Detail)
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

use std::path::Path;
use std::path::PathBuf;

use crate::Adapter;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Milliseconds::Fn as Millis;
use crate::Runner::Step::Input::Parse_Environment::Fn as Parse_Environment;
use crate::Runner::Step::Input::Split_Arguments::Fn as Split_Arguments;
use crate::Runner::Step::Path::Log_Path::Fn as Log_Path;
