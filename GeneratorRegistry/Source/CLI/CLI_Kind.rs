//! # GeneratorRegistry::CLI::CLI_Kind: kind of one CLI verb row
//!
//! ## Contract
//!
//! - `Enum`: kind of one CLI verb row.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::CLI`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.



/// Which CLI surface exposes a registry verb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	Codegen,

	Derivations,

	Domain,
}

use crate::Derivation::Derivations::Fn as Derivations;
