//! # Test::Validate::Incremental::Cache: incremental cache invalidation and identity tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `incremental_gate_identity_includes_related_ledger_outputs`,
//!   `incremental_outcome_cache_hits_unchanged_and_invalidates_on_input_change`,
//!   `incremental_outcome_cache_invalidates_on_owner_generator_and_configuration_change`,
//!   `incremental_outcome_cache_records_only_passes`,
//!   `incremental_owner_digest_resolves_registered_roots_and_refuses_unknown`,
//!   `incremental_report_cache_replays_exact_rows_and_invalidates_on_input_change`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cache/incremental_gate_identity_includes_related_ledger_outputs.rs"]
pub mod incremental_gate_identity_includes_related_ledger_outputs;

#[path = "Cache/incremental_outcome_cache_hits_unchanged_and_invalidates_on_input_change.rs"]
pub mod incremental_outcome_cache_hits_unchanged_and_invalidates_on_input_change;

#[path = "Cache/incremental_outcome_cache_invalidates_on_owner_generator_and_configuration_change.rs"]
pub mod incremental_outcome_cache_invalidates_on_owner_generator_and_configuration_change;

#[path = "Cache/incremental_outcome_cache_records_only_passes.rs"]
pub mod incremental_outcome_cache_records_only_passes;

#[path = "Cache/incremental_owner_digest_resolves_registered_roots_and_refuses_unknown.rs"]
pub mod incremental_owner_digest_resolves_registered_roots_and_refuses_unknown;

#[path = "Cache/incremental_report_cache_replays_exact_rows_and_invalidates_on_input_change.rs"]
pub mod incremental_report_cache_replays_exact_rows_and_invalidates_on_input_change;
