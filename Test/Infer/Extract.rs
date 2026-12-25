//! # Test::Infer::Extract: Extract cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `lower_refuses_an_absent_store_and_an_absent_source`,
//!   `parse_runs_rest_facts_and_extract_refuses_without_a_store`,
//!   `scan_refuses_an_absent_upstream_root`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Extract/lower_refuses_an_absent_store_and_an_absent_source.rs"]
pub mod lower_refuses_an_absent_store_and_an_absent_source;

#[path = "Extract/parse_runs_rest_facts_and_extract_refuses_without_a_store.rs"]
pub mod parse_runs_rest_facts_and_extract_refuses_without_a_store;

#[path = "Extract/scan_refuses_an_absent_upstream_root.rs"]
pub mod scan_refuses_an_absent_upstream_root;
