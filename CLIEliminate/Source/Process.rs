//! # CLIEliminate::Process: file discovery and per-file rewriting
//!
//! ## Contract
//!
//! - `Schema index`: declares `Collect` (candidate discovery), `File` (one
//!   file's plan), `Glob` (matcher compilation), `Propagate` (workspace async
//!   caller propagation), `Run` (the walk and output) and `Workspace`
//!   (workspace module snapshot and alias rules).
//! - `MUST` read each file once, transform it once and count it once
//!   (mechanism: `Run` zips the collected paths with the pool results).
//! - `MUST` write only when the pass is not a dry run (mechanism:
//!   `Run` `match Options.DryRun`).
//! - `MUST` report the first failure in discovery order (mechanism:
//!   `Runtime::Pool::Ordered::Each::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Collect` and `Workspace`
//!   read the tree and `Run` owns the totals.
//!
//! Because: matching, discovery and rewriting fail for different reasons, so
//! each is its own file.
//!
//! Schema index: `Process` declares the tree walk.

pub mod Collect;

pub mod File;

pub mod Glob;

pub mod Propagate;

pub mod Run;

pub mod Workspace;