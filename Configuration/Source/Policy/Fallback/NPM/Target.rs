//! # Policy::Fallback::NPM::Target: the default npm lookup target
//!
//! ## Contract
//!
//! - `Const`: `"latest"`, the default for `npm.target`: what an npm lookup asks
//!   for.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// What an npm lookup asks for.
pub const Const: &str = "latest";
