//! # Policy::Fallback::Concurrency: the default registry lookup concurrency
//!
//! ## Contract
//!
//! - `Const`: `12`, the default for `npm.concurrency`: how many registry
//!   lookups may run at the same time.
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

/// How many registry lookups may run at the same time.
pub const Const:u32 = 12;
