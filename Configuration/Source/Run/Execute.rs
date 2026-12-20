//! # Run::Execute: the standalone run entry
//!
//! ## Contract
//!
//! - `Fn()`: parse `Run::Argument::Struct` from the process arguments, call
//!   `Run::Process::Orchestrate::Fn`, report success, or log the failure and
//!   exit with status 1.
//! - `MUST` exit with status 1 when orchestration returns `Err`.
//!
//! ## Limits
//!
//! - Does not initialise a logger or resolve the environment itself; the
//!   orchestration belongs to `Run::Process::Orchestrate::Fn`.
//! - Exits the process on failure instead of returning a value.
//!
//! Because: wrapper scripts invoke a run as a program, so the entry owns the
//! exit status.

use clap::Parser;

use Evidential::Word;

use crate::{Run::Argument::Struct as Argument, Runtime::Report};

/// Parse the switches and run one development run.
pub fn Fn() {

	let Parsed = Argument::parse();

	match crate::Run::Process::Orchestrate::Fn(&Parsed) {
		Ok(_) => {
			Report::Line(Word::Done, &["Run process completed successfully."]);
		},

		Err(Cause) => {
			Report::Warn("run", Word::Fail, &format!("{Cause}"));

			std::process::exit(1);
		},
	}
}
