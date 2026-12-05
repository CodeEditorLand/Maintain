//! # Policy::Fallback::VerifyTimeout
//!
//! ## What this is
//!
//! The default Land uses for how long that command may run.
//!
//! ## Why it exists
//!
//! `Policy.json` is allowed to be partial, so every key it omits must still
//! resolve to the value Land has always behaved with. One file per default
//! keeps the value and the reason beside each other.
//!
//! ## What it refuses
//!
//! - A second default site: a verb that writes the value itself has moved a
//!   default out of this family.
//! - A dependency version: a version is a decision, never a default.

/// How many seconds that command may run.
pub const Const:u64 = 900;
