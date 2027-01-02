//! # Performance::Metrics::Cache: cache rows, family layout and per-shard compaction counters
//!
//! ## Contract
//!
//! - `Schema index`: declares `Layout`, `Row`, `Shard`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Layout;

pub mod Row;

pub mod Shard;
