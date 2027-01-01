//! # Policy::Fallback::General::Version: the default policy format version
//!
//! ## Contract
//!
//! - `Const`: `1`, the default for `version`: the policy format version this
//!   build understands.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// The policy format version this build understands.
pub const Const: u32 = 1;
