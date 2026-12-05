//! # Update::Require::Kind: how one package is installed
//!
//! ## What this is
//!
//! A closed enum of the three installers the inventory names: a global npm
//! package, a Rust binary, and a package the platform's own manager owns.
//!
//! ## Why it exists
//!
//! The inventory pins two packages today, and they are installed two
//! different ways: a global npm package comes from `pnpm add -g`, a Rust
//! binary from `cargo install --locked`. The kind is what lets the verb pick
//! the command without reading the name, and it is a closed set so a typo in
//! the file is refused when the file is read rather than silently producing
//! no install at all.
//!
//! ## What it refuses
//!
//! - A string: the file's three spellings are declared here, once, beside the
//!   variants they name.
//! - A catch-all: an unknown kind fails to parse instead of becoming a package
//!   nothing can install.
//! - Behaviour: the command a kind implies is chosen where it is run.

use serde::{Deserialize, Serialize};

/// How one package is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Enum {
	/// A global npm package, installed with `pnpm add -g`.
	#[serde(rename = "npm-global", alias = "NPMGlobal")]
	NPMGlobal,

	/// A Rust binary, installed with `cargo install --locked`.
	#[serde(rename = "cargo", alias = "Cargo")]
	Cargo,

	/// A package the platform's own package manager owns.
	#[serde(rename = "system", alias = "System")]
	System,
}
