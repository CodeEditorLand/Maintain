//! # Scenario::Runner::Execute::Process::ProcessRun: run one bounded one-shot process and record its logs
//!
//! ## Contract
//!
//! - `Fn`: Runs `program` with split `arguments`, optional `working_directory`,
//!   `environment` and timeout through `Adapter::Process::Run`, writes
//!   stdout/stderr to run-scoped log files, records both and compares the exit
//!   code with `expect_code`.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Execute::Process`; the parent module owns
//!   the shared contract.

/// Run one bounded one-shot process and record its logs.
pub(in crate::Runner) fn Fn(Step: &Step, Context: &Context, State: &mut State) -> Outcome {
	if Context.DryRun {
		return Skip(String::from("dry run: command suppressed"));
	}

	let Program = Arg_Or(Step, Context, "program", "");

	if Program.is_empty() {
		return Error(String::from("process-run needs a program"));
	}

	let Arguments =
		Split_Arguments(&Arg_Or(Step, Context, "arguments", ""));

	let Working =
		Arg(Step, Context, "working_directory").map(PathBuf::from);

	let Timeout = Arg(Step, Context, "timeout_ms")
		.and_then(|Value| Value.parse::<u64>().ok())
		.map(Duration::from_millis);

	let Expected: Option<i32> =
		Arg_Or(Step, Context, "expect_code", "0").parse().ok();

	let Environment = match Parse_Environment(&Arg_Or(
		Step,
		Context,
		"environment",
		"",
	)) {
		Ok(Entries) => Entries,

		Err(Text) => return Error(Text),
	};

	match Adapter::Process::Run(
		Path::new(&Program),
		&Arguments,
		Working.as_deref(),
		&Environment,
		Timeout,
	) {
		Ok(Completed) => {
			let Stdout_Log = match Log_Path(
				Step,
				Context,
				State,
				"stdout_log",
				&Step.ID,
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
				&Step.ID,
				"stderr.log",
			) {
				Ok(Path_Buf) => Path_Buf,

				Err(Text) => return Error(Text),
			};

			if let Err(Text) =
				std::fs::write(&Stdout_Log, &Completed.Stdout)
			{
				return Error(format!(
					"stdout log {}: {Text}",
					Stdout_Log.display()
				));
			}

			if let Err(Text) =
				std::fs::write(&Stderr_Log, &Completed.Stderr)
			{
				return Error(format!(
					"stderr log {}: {Text}",
					Stderr_Log.display()
				));
			}

			let Detail = format!(
				"status={} exitCode={} stdout={} stderr={} stdoutLog={} stderrLog={}",
				Completed.Status,
				Completed
					.Exit_Code
					.map(|Code| Code.to_string())
					.unwrap_or_else(|| String::from("none")),
				Truncate_Text(&Completed.Stdout, 300),
				Truncate_Text(&Completed.Stderr, 300),
				Stdout_Log.display(),
				Stderr_Log.display()
			);

			if Completed.Exit_Code == Expected {
				Pass(Detail)
			} else {
				Fail(Detail)
			}
		},

		Err(Error_Text) => Error(Error_Text),
	}
}

use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

use crate::Adapter;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::Outcome::Error::Fn as Error;
use crate::Runner::Outcome::Fail::Fn as Fail;
use crate::Runner::Outcome::Pass::Fn as Pass;
use crate::Runner::Outcome::Skip::Fn as Skip;
use crate::Runner::Outcome::Struct as Outcome;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
use crate::Runner::Step::Input::Argument_Or::Fn as Arg_Or;
use crate::Runner::Step::Input::Parse_Environment::Fn as Parse_Environment;
use crate::Runner::Step::Input::Split_Arguments::Fn as Split_Arguments;
use crate::Runner::Step::Path::Log_Path::Fn as Log_Path;
use crate::Runner::Step::Truncate_Text::Fn as Truncate_Text;
