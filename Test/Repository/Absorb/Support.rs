//! # Test::Repository::Absorb::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Commit`, `Opened`, `Scratch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Commit;

pub mod Opened;

pub mod Scratch;
