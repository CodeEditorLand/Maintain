
//! # Manifest::Kind: which ecosystem owns one manifest
//!
//! ## What this is
//!
//! A closed enum of the three dependency vocabularies the pass understands:
//! a `Cargo.toml`, a `package.json` and a `pyproject.toml`.
//!
//! ## Why it exists
//!
//! Discovery finds a file by name, and every later step has to know which
//! vocabulary that name belongs to: a Cargo section, an npm block, a Python
//! requirement. Spelling that as a variant means the writer cannot be handed
//! a `Cargo.toml` and asked for a `dependencies` block, and the report
//! cannot invent a fourth word for a file it does not understand.
//!
//! ## What it refuses
//!
//! - A string: a caller that typed `"cargo"` would be a second vocabulary
//!   beside this one.
//! - A catch-all: there is no `Other`, so an unclassified file never becomes
//!   a manifest and never reaches the writer.
//! - A lowercase command value: the parser spells `Cargo`, `NPM` and
//!   `Python` through the explicit value names, so the acronym is fully
//!   cased on the command line as it is in the file name.

use clap::ValueEnum;

/// Which ecosystem owns one manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// A `Cargo.toml`, whose entries live in dependency sections.
	#[value(name = "Cargo")]
	Cargo,

	/// A `package.json`, whose entries live in dependency blocks.
	#[value(name = "NPM")]
	NPM,

	/// A `pyproject.toml`, whose entries sit in a sibling requirements file.
	#[value(name = "Python")]
	Python,
}
