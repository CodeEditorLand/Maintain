//! # Policy::Fallback::Target: the default npm lookup target
//!
//! ## Contract
//!
//! - `Const`: `"latest"`, the default for `npm.target`: what an npm lookup asks
//!   for.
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

/// What an npm lookup asks for.
pub const Const:&str = "latest";
