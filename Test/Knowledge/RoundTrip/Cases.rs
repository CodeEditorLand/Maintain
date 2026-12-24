//! # Test::Knowledge::RoundTrip::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RoundTrip`, `reader_refuses_a_database_without_metadata`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod RoundTrip;

pub mod reader_refuses_a_database_without_metadata;
