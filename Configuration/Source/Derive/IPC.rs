//! # Derive::IPC: one channel operation, read from its own source
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the operation reader), `Identity` (the
//!   logical digest) and `Project` (the operation record).
//! - `MUST` carry type annotations as the source's own text, not a lowered type
//!   (mechanism: `Parameter::Type` and `Outcome::Type` are slices).
//! - Refuses a missing constant, class or method with `Err` naming what was
//!   looked for (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record.
//! - Does not derive `Effect`; classification is caller-declared policy.
//!
//! Schema index: `IPC` declares the extraction and its record.

#[path = "IPC/Extract.rs"]
pub mod Extract;

#[path = "IPC/Identity.rs"]
pub mod Identity;

#[path = "IPC/Project.rs"]
pub mod Project;
