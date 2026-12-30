//! # Repository::Read::Command::Run::Word: the words a report prints
//!
//! ## Contract
//!
//! - `Schema index`: declares `Label` (the word a report uses for a change) and
//!   `State` (the word a report uses for a submodule).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Label;

pub mod State;
