//! # GeneratorRegistry::Input::Declare_Digest: digest input declaration constructor
//!
//! ## Contract
//!
//! - `Fn`: digest input declaration constructor.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Input`; the parent owns the shared contract.

/// Declare one generation-ledger selector input (`path` or `path#Section`).
pub const fn Fn(Value: &'static str) -> Input_Declaration {
	Input_Declaration { Kind: Input_Kind::Digest, Value }
}

use crate::Input::Input_Declaration::Struct as Input_Declaration;
use crate::Input::Input_Kind::Enum as Input_Kind;
