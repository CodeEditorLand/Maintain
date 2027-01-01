//! # Policy::Fallback::Cargo::ExpandVersion: the default range expansion
//!
//! ## Contract
//!
//! - `Const`: `true`, the default for `cargo.expandVersions`: whether a
//!   requirement is widened to the locked version before it is rewritten.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// Whether a requirement is widened to the locked version before it is
/// rewritten.
pub const Const: bool = true;
