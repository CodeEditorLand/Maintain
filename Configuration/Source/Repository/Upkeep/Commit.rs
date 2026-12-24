//! # Repository::Upkeep::Commit: reset and save a repository
//!
//! ## Contract
//!
//! - `Schema index`: declares `Reset` (every mirror put back on its parent)
//!   and `Save` (commit, push and pull every repository of the tree).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Reset;

pub mod Save;
