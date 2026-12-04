//! Top-level entry point for the Eliminate module.

use clap::Parser;

use super::{CLI, Logger};

/// Initialise logging, parse CLI arguments, and run the elimination pipeline.
pub fn Fn() {
	Logger::Logger();

	match CLI::CLI::try_parse() {
		Ok(CLI) => {
			if let Err(E) = CLI.execute() {
				eprintln!("eliminate: error: {}", E);

				std::process::exit(1);
			}
		},

		Err(E) => {
			E.print().expect("Failed to print clap error");

			std::process::exit(E.exit_code());
		},
	}
}
