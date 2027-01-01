//! # Policy::Fallback::Verify::VerifyTimeout: the default resolution deadline
//!
//! ## Contract
//!
//! - `Const`: `900`, the default for `verify.timeout`: how many seconds that
//!   command may run.
//! - `MUST` be the one default for that key: `Policy::Defaults::Fn` reads it.
//!
//! ## Limits
//!
//! - Does not name a dependency version: a version is a decision, never a
//!   default.
//!
//! Because: the policy is the compiled defaults, so every key resolves to the
//! value Land has always used.

/// How many seconds that command may run.
pub const Const: u64 = 900;
