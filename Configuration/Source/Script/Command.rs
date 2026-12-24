//! # Script::Command: the `Script` verb and its profile command
//!
//! ## Contract
//!
//! - `Schema index`: declares `Profile` (list, show or validate the build
//!   profiles) and `Run` (the `Script` verb, one script over the whole tree).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Profile;

pub mod Run;
