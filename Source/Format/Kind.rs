//! # Format::Kind: the closed set of formatting passes
//!
//! ## What this is
//!
//! The six passes `--Only` selects from, and the word each one is called
//! by on the command line and in the report.
//!
//! ## Why it exists
//!
//! The tree is formatted by four programs and by three rules that are not
//! programs at all: the line ending and the final newline belong to the
//! repository, the blank line belongs to the tree's style, and a table
//! inside a Markdown file is text a pass can read, so all three are
//! normalised in Rust while each language is handed to the program that
//! already owns it. Naming all six as one closed set is what lets `--Only`
//! select from the same vocabulary the report counts, and it is why a file
//! is the target of exactly one formatter plus the line-ending rule rather
//! than of a list of strings.
//!
//! ## What it refuses
//!
//! - A catch-all: there is no `Other`, so a file this pass does not understand
//!   is never a target.
//! - A second vocabulary: the two variants whose word is a tool's name declare
//!   that spelling here, so a report line and a command line cannot disagree
//!   about what a pass is called.
//! - Behaviour: a variant names a pass, never how it runs.

use clap::ValueEnum;

/// The closed set of formatting passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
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
