//! # Policy::Fallback::IgnoreRustVersion: the default `rust-version` rule
//!
//! ## Contract
//!
//! - `Const`: `true`, the default for `cargo.ignoreRustVersion`: whether a pass
//!   may move past the manifest's `rust-version`.
//! - `MUST` be the one default for that key: `Policy::Load::Base` reads it when
//!   `Policy.json` omits the key.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: `Policy.json` is allowed to be partial, so an omitted key must
//! still resolve to the value Land has always used.

/// Whether a pass may move past the manifest's `rust-version`.
pub const Const:bool = true;
