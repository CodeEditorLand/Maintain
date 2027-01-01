//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of Feature verbs, one variant per command
//!   spelling (`Known`, `Line`, `Manifest`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `Feature` module owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The Feature verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {
	/// List every mechanism
	#[command(name = "Known")]
	Known,

	/// Print the feature list to pass to Cargo
	#[command(name = "Line")]
	Line {
		/// The mechanisms to resolve; repeatable and comma-separated
		#[arg(
			long = "Mechanism",
			value_delimiter = ',',
			required = true,
			alias = "mechanism"
		)]
		Mechanism: Vec<String>,
	},

	/// Print the build-dependencies line for one manifest
	#[command(name = "Manifest")]
	Manifest {
		/// The manifest file to read
		#[arg(long = "Path", alias = "path")]
		Path: PathBuf,

		/// The mechanisms to resolve; repeatable and comma-separated
		#[arg(
			long = "Mechanism",
			value_delimiter = ',',
			required = true,
			alias = "mechanism"
		)]
		Mechanism: Vec<String>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
