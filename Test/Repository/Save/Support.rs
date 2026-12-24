//! # Test::Repository::Save::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Opened`, `Scratch`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Opened.rs"]
pub mod Opened;

#[path = "Support/Scratch.rs"]
pub mod Scratch;
