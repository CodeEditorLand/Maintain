//! # Registry::Codegen::Find: look up a codegen verb row by enum variant
//!
//! ## Contract
//!
//! - `Fn(Operation)`: answer the `Codegen::Verb::Struct` row for a
//!   `Codegen::Engine::Verb::Enum` variant.
//!
//! ## Limits
//!
//! - Derived from `Codegen::Verbs::Fn`; no second lookup table.

/// Look up a codegen verb by enum variant.
pub fn Fn(
	Operation: crate::Codegen::Engine::Verb::Enum,
) -> Option<&'static Verb::Struct> {
	Verbs::Fn().iter().find(|Each| Each.Enum == Operation)
}

use super::Verb;
use super::Verbs;
