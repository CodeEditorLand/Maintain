//! # Test::Repository::Rebase::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Branch`, `Commit`, `Has`, `Opened`, `Scratch`, `Tip`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Branch;

pub mod Commit;

pub mod Has;

pub mod Opened;

pub mod Scratch;

pub mod Tip;
