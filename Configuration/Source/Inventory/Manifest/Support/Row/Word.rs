//! # Inventory::Manifest::Word: The word the table prints for one ecosystem.
//!
//! ## Contract
//!
//! - `Fn`: The word the table prints for one ecosystem.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// The word the table prints for one ecosystem.
pub fn Fn(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}

use crate::{
	Manifest::Kind,
	Runtime::Error::{Enum, Result::Type},
};
