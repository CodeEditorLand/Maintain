//! # Test::Validate::Naming::Fcd: legacy `.fcd` path guard tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones`,
//!   `fcd_scan_reports_no_legacy_reference_in_the_authored_tree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Fcd/fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones.rs"]
pub mod fcd_scan_flags_authored_legacy_paths_and_ignores_generated_or_validator_owned_ones;

#[path = "Fcd/fcd_scan_reports_no_legacy_reference_in_the_authored_tree.rs"]
pub mod fcd_scan_reports_no_legacy_reference_in_the_authored_tree;
