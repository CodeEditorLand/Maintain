//! # Eliminate::Log: the coloured logger an inlining run writes to
//!
//! ## What this is
//!
//! One `env_logger` initialisation with a coloured, human-readable line:
//! level, then message.
//!
//! ## Why it exists
//!
//! The verb reports per-binding detail through `log`, and the format decides
//! what an operator sees. `RUST_LOG` selects the level; `info` is the
//! default so a plain run still prints.
//!
//! ## What it refuses
//!
//! - A second initialisation: `init` is called once, here.
//! - A swallowed level: every level keeps a distinct colour.
//! - A timestamp: the line is read beside the file it names.

use colored::Colorize;

/// Initialise `env_logger` with a coloured, human-readable format.
pub fn Fn() {
	env_logger::Builder::from_env(
		env_logger::Env::default().default_filter_or("info"),
	)
	.format(|Buffer, Record| {
		use std::io::Write;

		let Level = match Record.level() {
			log::Level::Error => "ERROR".red().bold().to_string(),

			log::Level::Warn => "WARN ".yellow().bold().to_string(),

			log::Level::Info => "INFO ".green().to_string(),

			log::Level::Debug => "DEBUG".cyan().to_string(),

			log::Level::Trace => "TRACE".dimmed().to_string(),
		};

		writeln!(Buffer, "[{}] {}", Level, Record.args())
	})
	.init();
}
