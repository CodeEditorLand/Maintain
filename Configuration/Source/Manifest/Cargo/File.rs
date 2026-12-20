//! # Manifest::Cargo::File: a `Cargo.toml` split into lines and its entries
//!
//! ## Contract
//!
//! - `Struct`: a `Cargo.toml` as `Path`, `Lines` split on `\n`, and recognised
//!   dependency `Entries`.
//! - `Lines` MUST join with `\n` to reproduce the file exactly.
//! - `Entries` MUST index lines in `Lines`.
//!
//! ## Limits
//!
//! - Does not know whether the file is a workspace root, a member or neither.
//! - Does not parse TOML; `Entries` is a view over `Lines`.
//!
//! Because: a write must leave every byte it did not decide alone.

use std::path::PathBuf;

use crate::Manifest::Cargo::Entry;

/// A `Cargo.toml` split into lines and the entries found in them.
#[derive(Debug, Clone)]
pub struct Struct {

	/// The absolute path of the file.
	pub Path:PathBuf,

	/// The file split on `\n`, so joining them reproduces it exactly.
	pub Lines:Vec<String>,

	/// Every dependency declaration the scanner recognised.
	pub Entries:Vec<Entry::Struct>,
}
