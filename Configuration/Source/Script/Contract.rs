//! # Script::Contract: the closed sets of script operations and profiles
//!
//! ## Contract
//!
//! - `Schema index`: declares `Action` (the closed set of `Profile` operations)
//!   and `Verb` (the closed set of script operations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Action;

pub mod Verb;
