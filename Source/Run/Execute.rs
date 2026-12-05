
//! # Run::Execute: the standalone run entry
//!
//! ## What this is
//!
//! The one entry of the environment-driven run: initialise the logger, read
//! the switches, orchestrate the run, and exit non-zero when it fails.
//!
//! ## Why it exists
//!
//! The wrapper scripts call a run as a program, so the entry decides the
//! exit status. Keeping it apart from the orchestration means the failure
//! policy (log, then exit 1) is stated once and the orchestration stays a
//! value-returning function.
//!
//! ## What it refuses
//!
//! - A second orchestration: the work belongs to `Process`.
//! - A swallowed failure: an error is logged and the process exits 1.
//! - A silent logger: the initialiser runs before the first line.

use clap::Parser;
use log::{error, info};

use crate::Run::Argument::Struct as Argument;

/// Initialise the logger, read the switches, and run one development run.
pub fn Fn() {
	crate::Run::Log::Fn();

	let Parsed = Argument::parse();

	log::debug!("Parsed arguments: {:?}", Parsed);

	match crate::Run::Process::Orchestrate::Fn(&Parsed) {
		Ok(_) => info!("Run process completed successfully."),

		Err(Cause) => {
			error!("Run process failed: {}", Cause);

			std::process::exit(1);
		},
	}
}
