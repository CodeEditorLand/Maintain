//! # Repository::Upkeep::Commit::Reset::Resolve: what a reset reads first
//!
//! ## Contract
//!
//! - `Schema index`: declares `Parent` (the commit `Parent/HEAD` points at) and
//!   `Snap` (put every submodule back on its pin).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Parent;

pub mod Snap;
