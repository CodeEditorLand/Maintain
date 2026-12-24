//! # Run::Setup::Profile::Apply: merge and validate a run profile
//!
//! ## Contract
//!
//! - `Schema index`: declares `Merge` (the profile merge) and `Validate` (the
//!   profile validator).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Merge;

pub mod Validate;
