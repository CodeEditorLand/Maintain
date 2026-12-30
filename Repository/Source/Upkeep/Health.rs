//! # Repository::Upkeep::Health: cache, object and hook maintenance
//!
//! ## Contract
//!
//! - `Schema index`: declares `CommitGraph` (write the commit-graph cache),
//!   `Garbage` (pack loose objects and expire unreachable ones), `Hook` (point
//!   a repository at its tracked `.githooks`) and `PruneRemote` (drop stale
//!   tracking references).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod CommitGraph;

pub mod Garbage;

pub mod Hook;

pub mod PruneRemote;
