//! # Policy::Fallback::Incompatible: the default incompatible-bound rule
//!
//! ## Contract
//!
//! - `Const`: `true`, the default for `cargo.incompatible`: whether a pass may
//!   move across an incompatible version bound.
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

/// Whether a pass may move across an incompatible version bound.
pub const Const:bool = true;
