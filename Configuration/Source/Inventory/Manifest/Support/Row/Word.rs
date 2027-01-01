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
pub fn Fn(Kind:&Kind::ManifestKindEnum) -> &'static str {

	match Kind {
		Kind::ManifestKindEnum::Cargo => "cargo",

		Kind::ManifestKindEnum::NPM => "npm",

		Kind::ManifestKindEnum::Python => "python",
	}
}

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::Kind;
