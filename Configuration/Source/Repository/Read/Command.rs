//! # Repository::Read::Command: the `Repository` command and its report
//!
//! ## Contract
//!
//! - `Schema index`: declares `Outcome` (one seam result as a line a verb
//!   prints), `Run` (one operation over the tree) and `Verb` (the closed set
//!   of repository operations).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Outcome;

pub mod Run;

pub mod Verb;
