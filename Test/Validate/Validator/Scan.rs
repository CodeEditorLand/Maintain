//! # Test::Validate::Validator::Scan: scanning validator fixture tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files`,
//!   `json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests`,
//!   `json_boundary_pattern_matches_segments_and_wildcards`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Scan/boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files.rs"]
pub mod boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files;

#[path = "Scan/json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests.rs"]
pub mod json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests;

#[path = "Scan/json_boundary_pattern_matches_segments_and_wildcards.rs"]
pub mod json_boundary_pattern_matches_segments_and_wildcards;

