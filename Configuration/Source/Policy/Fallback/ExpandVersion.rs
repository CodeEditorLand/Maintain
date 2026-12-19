//! # Policy::Fallback::ExpandVersion: the default range expansion
//!
//! ## Contract
//!
//! - `Const`: `true`, the default for `cargo.expandVersions`: whether a
//!   requirement is widened to the locked version before it is rewritten.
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

/// Whether a requirement is widened to the locked version before it is
/// rewritten.
pub const Const:bool = true;
