//! # Configuration::Output::Format: how a resolution is printed
//!
//! ## What this is
//!
//! The three output formats the build and the run accept: a table, JSON, and
//! the environment form.
//!
//! ## Why it exists
//!
//! The build parser and the run parser once carried a copy each. One enum
//! means a format cannot exist on one command and be missing from the other,
//! and the printed words are decided in one `Display`.
//!
//! ## What it refuses
//!
//! - A derived command value: each variant states its PascalCase name.
//! - A second printed spelling: `Display` is the only place the words live.
//! - A default here: the caller's `default_value` names the default.

use clap::ValueEnum;

/// The output format of a resolution.
#[derive(Debug, Clone, ValueEnum)]
pub enum Enum {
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

impl std::fmt::Display for Enum {
	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Enum::Table => write!(Formatter, "table"),

			Enum::JSON => write!(Formatter, "json"),

			Enum::Environment => write!(Formatter, "env"),
		}
	}
}
