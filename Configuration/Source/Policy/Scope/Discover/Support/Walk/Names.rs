//! # Policy::Scope::Discover::Names: The names a manifest can have, and the ecosystem each one belongs to.
//!
//! ## Contract
//!
//! - `Const`: The names a manifest can have, and the ecosystem each one belongs
//!   to.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared
//!   contract.

/// The names a manifest can have, and the ecosystem each one belongs to.
pub const Const:[(&str, Kind::ManifestKindEnum); 3] = [
	("Cargo.toml", Kind::ManifestKindEnum::Cargo),

	("package.json", Kind::ManifestKindEnum::NPM),

	("pyproject.toml", Kind::ManifestKindEnum::Python),
];

use ::Manifest::Kind;
