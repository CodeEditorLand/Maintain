//! # Performance::Metrics::Render: JSON and JSONL report rendering
//!
//! ## Contract
//!
//! - `Schema index`: declares `JSON`, `JSONL`, `Line`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod JSON;

pub mod JSONL;

pub mod Line;
