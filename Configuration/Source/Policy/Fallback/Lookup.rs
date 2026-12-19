//! # Policy::Fallback::Lookup: the default lookup outside the chain
//!
//! ## Contract
//!
//! - `Const`: `"ncu"`, the default for `registry.fallback`: the lookup used for
//!   everything outside the chain.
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

/// The lookup used for everything outside the chain.
pub const Const:&str = "ncu";
