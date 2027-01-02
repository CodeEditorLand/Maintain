//! # Test::Validate::Validator::Scan: scanning validator fixture tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files`,
//!   `duplicate_guard_reports_local_guards_and_accepts_shared_owners`,
//!   `json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests`,
//!   `json_boundary_pattern_matches_segments_and_wildcards`,
//!   `port_channel_literals_flags_raw_literals_and_skips_tests_and_comments`,
//!   `silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline`,
//!   `whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Scan/boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files.rs"]
pub mod boundary_tokens_flags_new_raw_parses_and_ratchets_only_justified_legacy_files;

#[path = "Scan/duplicate_guard_reports_local_guards_and_accepts_shared_owners.rs"]
pub mod duplicate_guard_reports_local_guards_and_accepts_shared_owners;

#[path = "Scan/json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests.rs"]
pub mod json_boundary_flags_new_internal_json_and_allows_fixtures_and_external_manifests;

#[path = "Scan/json_boundary_pattern_matches_segments_and_wildcards.rs"]
pub mod json_boundary_pattern_matches_segments_and_wildcards;

#[path = "Scan/port_channel_literals_flags_raw_literals_and_skips_tests_and_comments.rs"]
pub mod port_channel_literals_flags_raw_literals_and_skips_tests_and_comments;

#[path = "Scan/silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline.rs"]
pub mod silent_failure_ratchet_flags_regressions_and_requires_an_explicit_justified_baseline;

#[path = "Scan/whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners.rs"]
pub mod whole_file_read_guard_flags_hash_compare_reads_and_accepts_streaming_owners;
