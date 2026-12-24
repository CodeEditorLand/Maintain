//! # Derive::Diff::Extract::Derive: the realization extraction entry points
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Receipt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Fn;

pub mod Receipt;
