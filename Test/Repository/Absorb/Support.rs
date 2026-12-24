//! # Test::Repository::Absorb::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Commit`, `Opened`, `Scratch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Commit.rs"]
pub mod Commit;

#[path = "Support/Opened.rs"]
pub mod Opened;

#[path = "Support/Scratch.rs"]
pub mod Scratch;
