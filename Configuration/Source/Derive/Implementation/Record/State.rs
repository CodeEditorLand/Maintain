//! # Derive::Implementation::Record::State: the implementation state records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Candidate`, `Completed`, `Counts`, `Flight`, `Row`, `StateRow`, `Transition`, `Verification`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Candidate;

pub mod Completed;

pub mod Counts;

pub mod Flight;

pub mod Row;

pub mod StateRow;

pub mod Transition;

pub mod Verification;
