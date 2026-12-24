//! # Run::Lifecycle: the development process and its status lines
//!
//! ## Contract
//!
//! - `Schema index`: declares `Log` (the status lines) and `Process` (the
//!   development process).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Log;

pub mod Process;
