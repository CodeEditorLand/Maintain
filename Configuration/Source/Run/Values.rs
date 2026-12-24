//! # Run::Values: the environment and the values a run falls back to
//!
//! ## Contract
//!
//! - `Schema index`: declares `Environment` (the environment merge) and
//!   `Fallback` (the fallback literals).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Environment;

pub mod Fallback;
