//! # CodegenIdentity::Identity::Constants::Types: the one generated TypeScript module path
//!
//! ## Contract
//!
//! - `Const`: the main generated TypeScript module.
//! - `Constants`: the compact generated scalar constants module re-exported by
//!   the main module.

/// The one generated TypeScript module under Common's generated package tree.
pub const Const: &str =
	"Element/Common/TypeScript/Generated/ProductIdentity.ts";

/// The compact generated TypeScript scalar constants module re-exported by the
/// main module.
pub const Constants: &str =
	"Element/Common/TypeScript/Generated/ProductIdentity/Constants.ts";
