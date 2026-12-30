//! # Run::Lifecycle: the development process and its status lines
//!
//! ## Contract
//!
//! - `Schema index`: declares `Process` (the development process); the status
//!   lines live in the `RunLog` leaf crate and are reached through `::RunLog`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Process;
