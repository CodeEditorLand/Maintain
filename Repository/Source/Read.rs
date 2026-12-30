//! # Repository::Read: locate, walk and report a repository
//!
//! ## Contract
//!
//! - `Schema index`: declares `Command` (the `Repository` command and its
//!   report), `Locate` (finding and opening a repository), `State` (the facts
//!   one repository reports) and `Walk` (the repository tree).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Command;

pub mod Locate;

pub mod State;

pub mod Walk;
