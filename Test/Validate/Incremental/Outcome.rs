//! # Test::Validate::Incremental::Outcome: incremental outcome reporting and bypass tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `cli_accepts_full_release_outcomes_and_jsonl_flags`,
//!   `incremental_bypass_scope_forces_cache_disabled_misses_and_skips_records`,
//!   `incremental_outcomes_report_cache_why_and_jsonl_rows`,
//!   `incremental_run_savings_counts_cache_outcomes_and_prefix`,
//!   `validate_options_default_keeps_cache_enabled_and_full_sets_no_cache`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Outcome/cli_accepts_full_release_outcomes_and_jsonl_flags.rs"]
pub mod cli_accepts_full_release_outcomes_and_jsonl_flags;

#[path = "Outcome/incremental_bypass_scope_forces_cache_disabled_misses_and_skips_records.rs"]
pub mod incremental_bypass_scope_forces_cache_disabled_misses_and_skips_records;

#[path = "Outcome/incremental_outcomes_report_cache_why_and_jsonl_rows.rs"]
pub mod incremental_outcomes_report_cache_why_and_jsonl_rows;

#[path = "Outcome/incremental_run_savings_counts_cache_outcomes_and_prefix.rs"]
pub mod incremental_run_savings_counts_cache_outcomes_and_prefix;

#[path = "Outcome/validate_options_default_keeps_cache_enabled_and_full_sets_no_cache.rs"]
pub mod validate_options_default_keeps_cache_enabled_and_full_sets_no_cache;
