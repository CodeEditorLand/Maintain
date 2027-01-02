//! # Test::Validate::Naming::Acronym: acronym casing normalization and ratchet tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones`,
//!   `acronym_naming_ratchet_reports_only_words_absent_from_the_baseline`,
//!   `acronym_naming_rejects_triple_colon_in_rust_code_but_allows_literals`,
//!   `acronym_naming_scan_skips_comments_strings_and_environment_names`,
//!   `acronym_owner_fn_is_byte_identical_and_validator_mappings_match`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Acronym/acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones.rs"]
pub mod acronym_naming_normalizes_boundary_words_and_preserves_canonical_ones;

#[path = "Acronym/acronym_naming_ratchet_reports_only_words_absent_from_the_baseline.rs"]
pub mod acronym_naming_ratchet_reports_only_words_absent_from_the_baseline;

#[path = "Acronym/acronym_naming_rejects_triple_colon_in_rust_code_but_allows_literals.rs"]
pub mod acronym_naming_rejects_triple_colon_in_rust_code_but_allows_literals;

#[path = "Acronym/acronym_naming_scan_skips_comments_strings_and_environment_names.rs"]
pub mod acronym_naming_scan_skips_comments_strings_and_environment_names;

#[path = "Acronym/acronym_owner_fn_is_byte_identical_and_validator_mappings_match.rs"]
pub mod acronym_owner_fn_is_byte_identical_and_validator_mappings_match;
