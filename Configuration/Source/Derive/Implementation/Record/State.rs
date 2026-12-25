//! # Derive::Implementation::Record::State: the implementation state records
//!
//! ## Contract
//!
//! - `Schema index`: declares `Candidate`, `Completed`, `Counts`, `Flight`,
//!   `Row`, `StateRow`, `Transition`, `Verification`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "State/Candidate.rs"]
pub mod Candidate;

#[path = "State/Completed.rs"]
pub mod Completed;

#[path = "State/Counts.rs"]
pub mod Counts;

#[path = "State/Flight.rs"]
pub mod Flight;

#[path = "State/Row.rs"]
pub mod Row;

#[path = "State/StateRow.rs"]
pub mod StateRow;

#[path = "State/Transition.rs"]
pub mod Transition;

#[path = "State/Verification.rs"]
pub mod Verification;
