//! # Derive::Diff::Extract::Derive: the realization extraction entry points
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn`, `Receipt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Derive/Fn.rs"]
pub mod Fn;

#[path = "Derive/Receipt.rs"]
pub mod Receipt;
