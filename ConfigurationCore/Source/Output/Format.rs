//! # ConfigurationCore::Output::Format: how a resolution is printed
//!
//! ## Contract
//!
//! - `OutputFormat`: the three output formats `Table`, `JSON` and
//!   `Environment`, accepted by clap under the value names `Table`, `JSON` and
//!   `Env`.
//! - `MUST` state each clap value name explicitly (mechanism: `#[value(name =
//!   "...")]`).
//! - `MUST` `Display` print exactly `table`, `json` and `env` (mechanism:
//!   `match` in the `Display` impl).
//!
//! ## Limits
//!
//! - Does not name a default: the caller's `default_value` does.
//! - Does not use the variant name as the clap value or the printed word: the
//!   clap value is `Env` and the printed word is `env`, not `Environment`.
//! - Does not render a resolution; the caller owns the rows and the JSON.

pub mod Display;

/// The output format of a resolution.
#[derive(Debug, Clone, ValueEnum)]
pub enum OutputFormat {
	/// One aligned row per value.
	#[value(name = "Table")]
	Table,

	/// One JSON object.
	#[value(name = "JSON")]
	JSON,

	/// One `KEY=VALUE` line per value, for a shell.
	#[value(name = "Env")]
	Environment,
}

use clap::ValueEnum;
