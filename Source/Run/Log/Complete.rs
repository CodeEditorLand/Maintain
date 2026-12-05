//! # Run::Log::Complete: the completion line
//!
//! ## What this is
//!
//! The one line a finished development server prints: green when it exited
//! zero, red when it did not.
//!
//! ## What it refuses
//!
//! - A rewritten text: the two sentences are the contract.

/// Log the completion of one run.
pub fn Fn(Success:bool) {
	use colored::Colorize;
	use log::info;

	match Success {
		true => {
			info!("{}", "Run completed successfully".green());
		},

		false => {
			info!("{}", "Run completed with errors".red());
		},
	}
}
