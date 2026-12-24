//! # Script::Release::Sign::Locate: Locate leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `Find`, `Find_Files`, `Resolve`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Find;

pub mod Find_Files;

pub mod Resolve;
