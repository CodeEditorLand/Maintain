//! # Policy::Fallback::Cargo::PinStyle: the default Cargo requirement spelling
//!
//! ## Contract
//!
//! - `Const`: `"exact"`, the default for `cargo.pinStyle`: the requirement
//!   spelling a Cargo write uses.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The requirement spelling a Cargo write uses.
pub const Const: &str = "exact";
