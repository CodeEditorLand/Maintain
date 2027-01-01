//! # Manifest::Kind: which ecosystem owns one manifest
//!
//! ## Contract
//!
//! - `ManifestKindEnum`: the closed set `Cargo`, `NPM`, `Python`, each with an explicit
//!   clap value name (`Cargo`, `NPM`, `Python`).
//! - `MUST NOT` add a catch-all variant; an unclassified file never becomes a
//!   manifest.
//! - Refuses a free-form string: the ecosystem is the enum type, not a string
//!   (mechanism: type).
//!
//! ## Limits
//!
//! - Does not map a file name or path to a variant; discovery decides the
//!   `Kind`.
//!
//! Because: every later step must know which vocabulary the file's name
//! belongs to.

/// Which ecosystem owns one manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ManifestKindEnum {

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

use clap::ValueEnum;
