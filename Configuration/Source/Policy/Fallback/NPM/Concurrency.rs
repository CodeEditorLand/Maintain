//! # Policy::Fallback::NPM::Concurrency: the default registry lookup concurrency
//!
//! ## Contract
//!
//! - `Const`: `12`, the default for `npm.concurrency`: how many registry
//!   lookups may run at the same time.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// How many registry lookups may run at the same time.
pub const Const: u32 = 12;
