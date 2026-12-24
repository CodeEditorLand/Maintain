//! # Derive::Diff::Project: the diff realization family
//!
//! ## Contract
//!
//! - `Schema`: the record schema string `"Land.Diff.Realization/0"` these
//!   values are written against.
//! - `Schema index`: declares `Realization` and `Receipt`.
//! - Refuses a quality claim: the records state selection, not qualification
//!   (mechanism: type: only name and expression form are stored).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own the
//!   records.
//!
//! Schema index: `Project` declares the records.

#[path = "Project/Realization.rs"]
pub mod Realization;

#[path = "Project/Receipt.rs"]
pub mod Receipt;

#[path = "Project/Schema.rs"]
pub mod Schema;
