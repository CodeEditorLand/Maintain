//! # Run::Log: the run's logger
//!
//! ## What this is
//!
//! The one initialiser of the global logger, and the nine line writers the
//! run uses: the banner, the environment dump, the success, failure and
//! warning lines, the start and completion lines, and the hot-reload and
//! watch status lines.
//!
//! ## Why it exists
//!
//! A wrapper greps these lines. One initialiser means the level prefix, the
//! colour and the default level are decided once instead of per call site,
//! and one writer per line means the text has one owner.
//!
//! ## What it refuses
//!
//! - A second initialiser: the global logger is set exactly once.
//! - A rewritten line: the prefix, the padding and the colour are the contract.
//! - A silent level: an unparsable `RUST_LOG` falls back to `info`.
//!
//! Implementation detail: `LogEnvironmentVariable` is the variable this file's own
//! initialiser reads, and no other definition reads it.

use std::io::Write;

use env_logger::Builder;
use log::LevelFilter;

/// The variable that sets the log level.
const LogEnvironmentVariable:&str = "RUST_LOG";

/// Initialise the global logger with coloured, prefixed output.
pub fn Fn() {
	Builder::from_env(LogEnvironmentVariable)
		.format(|Buffer, Record| {
			use colored::Colorize;

			let LevelText = match Record.level() {
				log::Level::Error => "ERROR".red(),
				log::Level::Warn => "WARN ".yellow(),
				log::Level::Info => "INFO ".green(),
				log::Level::Debug => "DEBUG".blue(),
				log::Level::Trace => "TRACE".magenta(),
			};

			let Module = Record.target().split("::").last().unwrap_or("Run");

			writeln!(
				Buffer,
				"{} [{}] {}",
				LevelText,
				Module.white().bold(),
				Record.args()
			)
		})
		.filter(None, LevelFilter::Info)
		.init();
}

pub mod Complete;

pub mod Environment;

pub mod Failure;

pub mod Header;

pub mod HotReload;

pub mod Start;

pub mod Success;

pub mod Warning;

pub mod Watch;
