//! # Policy::Fallback::VerifyTimeout: the default resolution deadline
//!
//! ## Contract
//!
//! - `Const`: `900`, the default for `verify.timeout`: how many seconds that
//!   command may run.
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

/// How many seconds that command may run.
pub const Const:u64 = 900;
