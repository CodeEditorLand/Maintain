//! # Codegen::Generator::Identity::Constants::Mirrors: the shared TypeScript identity copies
//!
//! ## Contract
//!
//! - `Const`: the generated TypeScript identity modules in Wind and Cocoon.
//!   Both Elements consume the same document as Sky's `Types::Const` module,
//!   but neither depends on Sky, so each receives its own generated copy.
//!
//! ## Limits
//!
//! - Paths are relative to the Land root; `Fn::Fn` writes each one only when
//!   its bytes differ.

/// The generated TypeScript identity modules outside Sky.
pub const Const:[&str; 2] = [
	"Element/Wind/Source/Function/Generated/ProductIdentity.ts",
	"Element/Cocoon/Source/Protocol/Generated/ProductIdentity.ts",
];
