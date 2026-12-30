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
pub const Const:[(&str, Kind::Enum); 3] = [
	("Cargo.toml", Kind::Enum::Cargo),
	("package.json", Kind::Enum::NPM),
	("pyproject.toml", Kind::Enum::Python),
];

use ::Generator::Runtime::Error::Result::Type;

use crate::Manifest::{Kind, Struct};
