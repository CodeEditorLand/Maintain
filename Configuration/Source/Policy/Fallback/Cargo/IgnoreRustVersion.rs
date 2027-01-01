//! # Policy::Fallback::Cargo::IgnoreRustVersion: the default `rust-version` rule
//!
//! ## Contract
//!
//! - `Const`: `true`, the default for `cargo.ignoreRustVersion`: whether a pass
//!   may move past the manifest's `rust-version`.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// Whether a pass may move past the manifest's `rust-version`.
pub const Const: bool = true;
