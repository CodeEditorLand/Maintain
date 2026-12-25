//! # Test::Repository::Rebase::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Branch`, `Commit`, `Has`, `Opened`, `Scratch`,
//!   `Tip`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Branch.rs"]
pub mod Branch;

#[path = "Support/Commit.rs"]
pub mod Commit;

#[path = "Support/Has.rs"]
pub mod Has;

#[path = "Support/Opened.rs"]
pub mod Opened;

#[path = "Support/Scratch.rs"]
pub mod Scratch;

#[path = "Support/Tip.rs"]
pub mod Tip;
