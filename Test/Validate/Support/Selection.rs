//! # Test::Validate::Support::Selection: selection plan and name-projection helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Impact`, `Names`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Selection/Impact.rs"]
pub mod Impact;

#[path = "Selection/Names.rs"]
pub mod Names;
