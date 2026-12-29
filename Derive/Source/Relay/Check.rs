//! # Derive::Relay::Check: the relay vocabulary, report and validation
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fallback`, `Report`, `Validate`, `Vocabulary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Check/Fallback.rs"]
pub mod Fallback;

#[path = "Check/Report.rs"]
pub mod Report;

#[path = "Check/Validate.rs"]
pub mod Validate;

#[path = "Check/Vocabulary.rs"]
pub mod Vocabulary;
