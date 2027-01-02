//! # Test::Validate::Naming: legacy `.fcd` naming path guard tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fcd`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Naming/Fcd.rs"]
pub mod Fcd;
