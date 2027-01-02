//! # Performance::Metrics::Report: the unified metrics report row, schema and fan-out
//!
//! ## Contract
//!
//! - `Schema index`: declares `Fanout`, `Row`, `Schema`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Fanout;

pub mod Row;

pub mod Schema;
