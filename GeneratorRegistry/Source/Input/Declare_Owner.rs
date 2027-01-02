//! # GeneratorRegistry::Input::Declare_Owner: owner input declaration constructor
//!
//! ## Contract
//!
//! - `Fn`: owner input declaration constructor.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Input`; the parent owns the shared contract.

/// Declare one owner input (`GeneratorRegistry::Owners` name).
pub const fn Fn(Value: &'static str) -> Input_Declaration {
	Input_Declaration { Kind: Input_Kind::Owner, Value }
}

use crate::Input::Input_Declaration::Struct as Input_Declaration;
use crate::Input::Input_Kind::Enum as Input_Kind;
