//! # Performance::Metrics::Savings: cache, run, JSON and summary savings projections
//!
//! ## Contract
//!
//! - `Schema index`: declares `Cache`, `JSON`, `Run`, `Summary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Cache;

pub mod JSON;

pub mod Run;

pub mod Summary;
