//! # Run::Entry::Execute: the standalone run entry
//!
//! ## Contract
//!
//! - `Fn()`: parse `Run::Setup::Argument::Struct` from the process arguments,
//!   call `Run::Lifecycle::Process::Orchestrate::Fn`, report success, or log
//!   the failure and exit with status 1.
//! - `MUST` exit with status 1 when orchestration returns `Err`.
//!
//! ## Limits
//!
//! - Does not initialise a logger or resolve the environment itself; the
//!   orchestration belongs to `Run::Lifecycle::Process::Orchestrate::Fn`.
//! - Exits the process on failure instead of returning a value.
//!
//! Because: wrapper scripts invoke a run as a program, so the entry owns the
//! exit status.

/// Parse the switches and run one development run.
pub fn Fn() {
	match crate::Run::Lifecycle::Process::Orchestrate::Fn(&Argument::parse()) {
		Ok(_) => {
			Report::Line(Word::Done, &["Run process completed successfully."]);
		},

		Err(Cause) => {
			Report::Warn("run", Word::Fail, &format!("{Cause}"));

			std::process::exit(1);
		},
	}
}

use clap::Parser;
use Evidential::Record::Word::Enum::Enum as Word;

use crate::{
	Run::Setup::Argument::Struct as Argument,
};
use ::Runtime::Report;
