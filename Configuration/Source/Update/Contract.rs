//! # Update::Contract: the closed sets of update operations and ecosystems
//!
//! ## Contract
//!
//! - `Schema index`: declares `Ecosystem` (which ecosystem one run covers) and
//!   `Verb` (the closed set of update operations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Ecosystem;

pub mod Verb;
