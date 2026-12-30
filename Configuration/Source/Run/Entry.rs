//! # Run::Entry: the standalone entry and the ways a run fails
//!
//! ## Contract
//!
//! - `Schema index`: declares `Execute` (the standalone entry); the failure
//!   enum lives in the `RunError` leaf crate and is reached through
//!   `::RunError::{Enum, Result::Type}`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Execute;
