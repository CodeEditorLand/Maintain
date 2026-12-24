//! # Script::Command::Profile::Query: Query leaves
//!
//! ## Contract
//!
//! - `Schema index`: declares `List`, `Show`, `Validate`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod List;

pub mod Show;

pub mod Validate;
