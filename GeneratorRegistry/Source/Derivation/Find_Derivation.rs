//! # GeneratorRegistry::Derivation::Find_Derivation: derivation lookup by id
//!
//! ## Contract
//!
//! - `Fn`: derivation lookup by id.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Derivation`; the parent owns the shared contract.

/// Look up a catalog derivation by domain id.
pub fn Fn(ID: &str) -> Option<&'static Derivation> {
	Derivations().iter().find(|Each| Each.ID == ID)
}

use crate::Derivation::Struct as Derivation;
use crate::Derivation::Derivations::Fn as Derivations;
