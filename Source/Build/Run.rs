
//! # Build::Run: the environment-driven build entry point
//!
//! ## What this is
//!
//! The legacy entry: initialise the logger, parse the environment-driven
//! argument set, run the orchestration, and turn a failure into an exit
//! status.
//!
//! ## Why it exists
//!
//! The wrapper scripts invoke the binary as
//! `Maintain -- pnpm tauri build --debug` and describe the build entirely
//! through environment variables. This is the only path that reads them, so
//! it is the only place that decides the process status.
//!
//! ## What it refuses
//!
//! - A returned error: the caller is a script, so the status is the answer.
//! - A second parse: the argument set is `Argument::Struct`.
//! - A swallowed cause: the message is logged before the exit.
//!
//! Implementation detail: `test_fn_exists` is the discovery identity of the
//! case and is not renamed.

use clap::Parser;
use log::{error, info};

use crate::Build::Argument::Struct;
use crate::Build::Log::Fn as Log;
use crate::Build::Process::Run::Fn as Process;

/// Parse the environment-driven arguments and run one build.
pub fn Fn() {
	// Step 1: Initialise the logger with coloured output.
	Log();

	// Step 2: Parse command-line arguments and environment variables.
	let Argument = Struct::parse();

	log::debug!("Parsed arguments: {:?}", Argument);

	// Step 3: Execute the build orchestration process.
	match Process(&Argument) {
		Ok(_) => info!("Build process completed successfully."),

		Err(Cause) => {
			error!("Build process failed: {}", Cause);

			std::process::exit(1);
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn test_fn_exists() {
		// Verify the function compiles and is callable.
		// (actual execution would be integration tests)
		let _ = Fn as fn();
	}
}
