//! # Derive::Relay::Check: the relay vocabulary, report and validation
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fallback`, `Report`, `Validate`, `Vocabulary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Fallback;

pub mod Report;

pub mod Validate;

pub mod Vocabulary;
