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
pub(in crate::Debug) fn Fn(Kind: &Kind::ManifestKindEnum) -> &'static str {
	match Kind {
		Kind::ManifestKindEnum::Cargo => "cargo",

		Kind::ManifestKindEnum::NPM => "npm",

		Kind::ManifestKindEnum::Python => "python",
	}
}

use ::Manifest::Kind;
