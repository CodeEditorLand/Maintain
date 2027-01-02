//! # CLIEliminate::Process::File: one file, read, transformed, written
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn` (the per-file pass), `Plan` (the
//!   in-memory per-file plan) and `Refused` (the library-error mapping).
//! - `MUST NOT` print anything (mechanism: no output in `Fn`; `Run` prints).
//! - `MUST NOT` write on a dry run (mechanism: `match Options.DryRun`).
//! - Refuses an unreadable file, a parse failure and a write failure
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; `Fn` owns the pass,
//!   `Plan` owns the in-memory transform and `Refused` maps the library error.
//!
//! Because: the byte-preserving inliner keeps the author's comments, which an
//! AST renderer drops, and the caller owns the printed order.
//!
//! Schema index: `File` declares the per-file pass.

pub mod Fn;

pub mod Plan;

pub mod Refused;