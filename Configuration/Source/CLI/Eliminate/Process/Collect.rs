//! # CLI::Eliminate::Process::Collect: the files the matcher selects
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fn` (the file walk) and `Keep` (the directory
//!   fence predicate).
//! - `MUST` prune build outputs and vendored trees before entering them
//!   (mechanism: `Runtime::Walk::Skip::Keep::Fn` as the `Runtime::Walk` fence);
//!   generated trees are walked because their emitters ran the Eliminate stage.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; `Fn` owns the walk and
//!   `Keep` owns the directory decision.
//!
//! Because: the relative path is what the glob is written against, and the
//! walk hands every entry one; a linked tree could be walked twice or cycle.
//!
//! Schema index: `Collect` declares the file selection.

pub mod Fn;

pub mod Keep;
