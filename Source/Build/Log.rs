//! # Build::Log: the build's logger
//!
//! ## What this is
//!
//! The one initialiser of the global logger: it reads `RUST_LOG`, defaults
//! to `info`, and prints `[Build] [LEVEL]: message` with a colour per level.
//!
//! ## Why it exists
//!
//! The build prints a fixed banner and a per-step line, and a wrapper greps
//! both. One initialiser means the prefix, the colour and the default level
//! are decided once instead of per call site.
//!
//! ## What it refuses
//!
//! - A second initialiser: the global logger is set exactly once.
//! - A silent level: an unparsable `RUST_LOG` falls back to `info`.
//! - A missing target: the module path is the log target.

use std::{env, io::Write};

use colored::*;
use env_logger::Builder;
use log::LevelFilter;

/// The variable that sets the log level.
const LogEnvironmentVariable:&str = "RUST_LOG";

/// Initialise the global logger with coloured, prefixed output.
pub fn Fn() {
	let LevelText =
		env::var(LogEnvironmentVariable).unwrap_or_else(|_| "info".to_string());

	let LogLevel =
		LevelText.parse::<LevelFilter>().unwrap_or(LevelFilter::Info);

	Builder::new()
		.filter_level(LogLevel)
		.format(|Buffer, Record| {
			let LevelStyle = match Record.level() {
				log::Level::Error => "ERROR".red().bold(),

				log::Level::Warn => "WARN".yellow().bold(),

				log::Level::Info => "INFO".green(),

				log::Level::Debug => "DEBUG".blue(),

				log::Level::Trace => "TRACE".magenta(),
			};

			writeln!(
				Buffer,
				"[{}] [{}]: {}",
				"Build".red(),
				LevelStyle,
				Record.args()
			)
		})
		.parse_default_env()
		.init();
}
