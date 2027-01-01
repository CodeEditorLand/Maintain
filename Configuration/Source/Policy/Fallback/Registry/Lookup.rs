//! # Policy::Fallback::Registry::Lookup: the default lookup outside the chain
//!
//! ## Contract
//!
//! - `Const`: `"ncu"`, the default for `registry.fallback`: the lookup used for
//!   everything outside the chain.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The lookup used for everything outside the chain.
pub const Const: &str = "ncu";
