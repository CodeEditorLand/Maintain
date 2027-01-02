//! # Format::Integrity::Backup: bounded pre-external snapshot and restore of parser-scanned targets
//!
//! ## Contract
//!
//! - `Take::Fn(Targets) -> Option<Vec<(PathBuf, Vec<u8>)>>`: snapshots the raw
//!   bytes of every parser-scanned (Rust/TypeScript/JavaScript), non-test target
//!   before external formatters run, skipping paths on canonical
//!   `Boundary::Test_Path::Fn`. Returns `None` (rollback disabled) when any
//!   snapshot read fails or the total size would exceed `Budget::Const`, so a
//!   restore is never partial.
//! - `Restore::Fn(Entries) -> Result<(), String>`: writes each snapshot back
//!   through `crate::Write::Fn` (the transient-lock retry writer) and returns
//!   the joined failures.
//!
//! ## Limits
//!
//! - Snapshots only parser-scanned non-test targets up to `Budget::Const`
//!   (64 MiB total); shell, Python, Markdown and over-budget trees are not
//!   restored. External programs can still write targets outside the walk.
//! - Category router; the leaves own the behavior.

pub mod Budget;

pub mod Restore;

pub mod Take;
