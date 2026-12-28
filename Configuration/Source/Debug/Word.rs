//! # Debug::Word: the word the dump prints for one ecosystem
//!
//! ## Contract
//!
//! - `Fn(Kind) -> &'static str`: the word the dump prints for one ecosystem.
//!
//! ## Limits
//!
//! - Covers only `cargo`, `npm` and `python`.

/// The word the dump prints for one ecosystem.
pub(in crate::Debug) fn Fn(Kind:&Kind::Enum) -> &'static str {

	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}

use crate::Manifest::Kind;
