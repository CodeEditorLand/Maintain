//! # Policy::Fallback::Root: the default scope roots
//!
//! ## Contract
//!
//! - `Const`: `[".", "Element"]`, the default for `scope.roots`: the
//!   directories a walk starts from.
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

/// The directories a walk starts from.
pub const Const:[&str; 2] = [".", "Element"];
