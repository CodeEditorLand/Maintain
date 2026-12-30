//! # Repository::Read::State: the facts one repository reports about itself
//!
//! ## Contract
//!
//! - `Schema index`: declares `Change` (one path a repository reports as
//!   different), `Identity` (the owner and name of each remote), `Report`
//!   (everything one repository reports) and `Status` (every path reported as
//!   different).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Change;

pub mod Identity;

pub mod Report;

pub mod Status;
