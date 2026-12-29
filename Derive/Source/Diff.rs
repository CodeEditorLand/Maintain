//! # Derive::Diff: upstream's own realization selection
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the `linesDiffComputers` reader) and
//!   `Project` (the realization and receipt records).
//! - `MUST` record selectable backends as data: name and producing expression
//!   form, not qualification (mechanism: record types).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the records.
//! - Does not qualify or describe the behaviour of a backend.
//!
//! Schema index: `Diff` declares its child modules.

#[path = "Diff/Extract.rs"]
pub mod Extract;

#[path = "Diff/Project.rs"]
pub mod Project;
