//! # GeneratorRegistry::Input::Declare_File: file input declaration constructor
//!
//! ## Contract
//!
//! - `Fn`: file input declaration constructor.
//!
//! ## Limits
//!
//! - One leaf of `GeneratorRegistry::Input`; the parent owns the shared contract.

/// Declare one file, directory or glob input.
pub const fn Fn(Value: &'static str) -> Input_Declaration {
	Input_Declaration { Kind: Input_Kind::File, Value }
}

use crate::Input::Input_Declaration::Struct as Input_Declaration;
use crate::Input::Input_Kind::Enum as Input_Kind;
