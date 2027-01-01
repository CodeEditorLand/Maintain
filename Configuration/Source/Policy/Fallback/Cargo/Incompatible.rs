//! # Policy::Fallback::Cargo::Incompatible: the default incompatible-bound rule
//!
//! ## Contract
//!
//! - `Const`: `true`, the default for `cargo.incompatible`: whether a pass may
//!   move across an incompatible version bound.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// Whether a pass may move across an incompatible version bound.
pub const Const: bool = true;
