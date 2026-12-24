//! # Run::Entry: the standalone entry and the ways a run fails
//!
//! ## Contract
//!
//! - `Schema index`: declares `Error` (the failure enum) and `Execute` (the
//!   standalone entry).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Error;

pub mod Execute;
