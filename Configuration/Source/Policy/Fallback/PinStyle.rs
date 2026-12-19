//! # Policy::Fallback::PinStyle: the default Cargo requirement spelling
//!
//! ## Contract
//!
//! - `Const`: `"exact"`, the default for `cargo.pinStyle`: the requirement
//!   spelling a Cargo write uses.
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

/// The requirement spelling a Cargo write uses.
pub const Const:&str = "exact";
