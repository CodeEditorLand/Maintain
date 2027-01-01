//! # Build::Driver::Run: the environment-driven build entry point
//!
//! ## Contract
//!
//! - `Fn()`: parses `Argument::Struct`, runs the orchestration, logs the
//!   outcome and exits with status 1 on failure.
//! - `MUST NOT` return an error; the caller is a script and the process status
//!   is the answer.
//! - Refuses a failed build when `Process` returns `Err` (mechanism: `match`
//!   plus `std::process::exit(1)`).
//!
//! ## Limits
//!
//! - Does not report failure to a Rust caller other than the exit status.
//! - Does not re-parse arguments; `Argument::Struct::parse()` is the only
//!   parser.
//!
//! Implementation detail: `test_fn_exists` is the discovery identity of the
//! case and is not renamed.

/// Parse the environment-driven arguments and run one build.
pub fn Fn() {

	// Parse command-line arguments and environment variables.
	let Argument = BuildArgument::parse();

	// Execute the build orchestration process.
	match Process(&Argument) {
		Ok(_) => {
			Report::Line(
				Word::Done,

				&["Build process completed successfully."],
			);
		},

		Err(Cause) => {
			Report::Warn("build", Word::Fail, &format!("{Cause}"));

			std::process::exit(1);
		},
	}
}

/// Proves `Fn` exists with the expected signature; refuses to execute a build.
#[cfg(test)]
mod Tests {
	/// Asserts `Fn` can be coerced to `fn()`.
	#[test]
	fn test_fn_exists() {
		// Verify the function compiles and is callable.
		// (actual execution would be integration tests)
		let _ = Fn as fn();
	}

	use super::*;
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Runtime::Report;

use clap::Parser;

use ::BuildArgument::BuildArgument;

use crate::Build::{
	Transaction::Process::Fn as Process,
};
