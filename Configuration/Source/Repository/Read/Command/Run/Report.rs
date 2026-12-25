//! # Repository::Read::Command::Run::Report: the report one operation renders
//!
//! ## Contract
//!
//! - `Schema index`: declares `Block` (one repository's report for one
//!   operation), `Line` (one repository and the message its verb returned) and
//!   `Show` (the status rendering of one repository).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Block;

pub mod Line;

pub mod Show;
