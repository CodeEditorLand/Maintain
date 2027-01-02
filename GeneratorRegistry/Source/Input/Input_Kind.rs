//! # GeneratorRegistry::Input::Input_Kind: kind of one registry input declaration
//!
//! ## Contract
//!
//! - `Enum`: kind of one registry input declaration.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::Input`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.

pub mod Label;

/// How one declared validator or gate input is matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// A root-relative file, directory or glob.
	File,

	/// A `GeneratorRegistry::Owners` name whose tree or generated outputs are
	/// read.
	Owner,

	/// A generation-ledger input or output selector (`path` or `path#Section`).
	Digest,
}

use crate::Owner::Struct as Owner;
