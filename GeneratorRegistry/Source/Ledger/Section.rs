//! # GeneratorRegistry::Ledger::Section: which committed table a derivation row projects
//!
//! ## Contract
//!
//! - `Enum`: which committed table a derivation row projects.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::Ledger`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.



/// Which section of the generation ledger owns a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	Generators,

	Artifacts,
}

use crate::Generator::Generators::Fn as Generators;
