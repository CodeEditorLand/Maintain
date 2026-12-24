//! # Run::Values::Environment::Merge: the four-layer merge and its checks
//!
//! ## Contract
//!
//! - `Schema index`: declares `Filter` (the run-variable filter), `Resolve`
//!   (the four-layer merge), `Validate` (the environment validator) and
//!   `Workbench` (the enabled workbench).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Filter;

pub mod Resolve;

pub mod Validate;

pub mod Workbench;
