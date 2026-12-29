//! # Test::Knowledge::RoundTrip::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RoundTrip`,
//!   `reader_refuses_a_database_without_metadata`,
//!   `ask_one_matches_the_full_read`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/RoundTrip.rs"]
pub mod RoundTrip;

#[path = "Cases/reader_refuses_a_database_without_metadata.rs"]
pub mod reader_refuses_a_database_without_metadata;

#[path = "Cases/ask_one_matches_the_full_read.rs"]
pub mod ask_one_matches_the_full_read;
