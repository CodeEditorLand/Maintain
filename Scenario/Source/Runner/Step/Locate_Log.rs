//! # Scenario::Runner::Step::Locate_Log: Runs the log locate step and stores its artifacts.
//!
//! ## Contract
//!
//! - `Fn`: Runs the log locate step and stores its artifacts.
//!
//! ## Limits
//!
//! - One leaf of `Scenario::Runner::Step`; the parent module owns the shared
//!   contract.

/// Runs the log locate step and stores its artifacts.
pub(in crate::Runner) fn Fn(
	Step: &Step,

	Context: &Context,

	State: &mut State,
) -> Result<Log::Summary, String> {
	let Options = Log::Locate::Options {
		Explicit_Path: Arg(Step, Context, "explicit_path").map(PathBuf::from),

		Logs_Directory: Arg(Step, Context, "logs_directory").map(PathBuf::from),
	};

	let Environment = Log::Locate::Environment::Current();

	let Located = Log::Locate::Fn(&Options, &Environment);

	let Summary = Log::Summarize(&Located);

	State.Located = Some(Located);

	State.Summary = Some(Summary.clone());

	Ok(Summary)
}

use std::path::PathBuf;

use crate::Log;
use crate::Model::Step;
use crate::Runner::Context::Struct as Context;
use crate::Runner::State::Struct as State;
use crate::Runner::Step::Input::Argument::Fn as Arg;
