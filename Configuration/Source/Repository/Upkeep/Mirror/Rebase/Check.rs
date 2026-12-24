//! # Repository::Upkeep::Mirror::Rebase::Check: Check leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Conflicts`, `Dirty`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Conflicts;

pub mod Dirty;
