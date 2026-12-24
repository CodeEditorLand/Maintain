//! # Repository::Upkeep::Mirror: advance, branch, merge and rebase a mirror
//!
//! ## Contract
//!
//! - `Schema index`: declares `Advance` (pin, commit, push and sync, deepest
//!   first), `Branch` (every repository standing on one branch), `Merge`
//!   (bring the parent's branch into ours) and `Rebase` (every `Integration`
//!   replayed onto its `Current`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Advance;

pub mod Branch;

pub mod Merge;

pub mod Rebase;
