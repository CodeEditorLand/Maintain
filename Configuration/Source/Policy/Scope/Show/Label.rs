//! # Policy::Scope::Show::Label: The word the table prints for one ecosystem.
//!
//! ## Contract
//!
//! - `Fn`: The word the table prints for one ecosystem.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Show`; the parent module owns the shared
//!   contract.

/// The word the table prints for one ecosystem.
pub fn Fn(Kind:&Kind::Enum) -> &'static str {
	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}

use ::Generator::Runtime::Error::Result::Type;

use crate::Manifest::Kind;
