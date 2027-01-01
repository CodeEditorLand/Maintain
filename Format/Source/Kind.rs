//! # Format::Kind: the closed set of formatting passes
//!
//! ## Contract
//!
//! - `FormatKindEnum`: the six passes `--Only` selects from, each with its CLI and report
//!   word: `Shell`, `Rust`, `Prettier`, `Python`, `Markdown` and `Dos2Unix`
//!   (mechanism: `#[value(name = "...")]` on every variant).
//! - `MUST` stay a closed set with no catch-all variant (mechanism: `enum` with
//!   no `Other`).
//!
//! ## Limits
//!
//! - Names a pass only; it carries no behaviour and no extension table
//!   (`Dispatch` owns the extensions).
//! - Does not validate that a report line and a command line agree beyond the
//!   one `#[value(name)]` spelling shared by both.

/// The closed set of formatting passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum FormatKindEnum {

	/// Format shell scripts with `shfmt`.
	#[value(name = "Shell")]
	Shell,

	/// Format Rust with `rustfmt`.
	#[value(name = "Rust")]
	Rust,

	/// Format every file Prettier owns: TypeScript, JavaScript, JSON,
	/// styles, markup, templates, TOML and YAML.
	#[value(name = "Prettier")]
	Prettier,

	/// Format Python with `ruff format`.
	#[value(name = "Python")]
	Python,

	/// Normalise the tables inside a Markdown file.
	#[value(name = "Markdown")]
	Markdown,

	/// Normalise the line endings and the final newline of a text file.
	#[value(name = "Dos2Unix")]
	Dos2Unix,
}

use clap::ValueEnum;
