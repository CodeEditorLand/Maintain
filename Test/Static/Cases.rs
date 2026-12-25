//! # Test::Static::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `a_dry_run_refuses_a_store_that_fails_its_checks`,
//!   `ignoring_a_motif_records_a_decision_and_claims_it`,
//!   `proposing_advances_and_is_idempotent`,
//!   `promoting_needs_admission_and_writes_the_kind`,
//!   `splitting_sessions_is_deterministic`,
//!   `triage_ignores_every_unclaimed_motif`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/a_dry_run_refuses_a_store_that_fails_its_checks.rs"]
pub mod a_dry_run_refuses_a_store_that_fails_its_checks;

#[path = "Cases/ignoring_a_motif_records_a_decision_and_claims_it.rs"]
pub mod ignoring_a_motif_records_a_decision_and_claims_it;

#[path = "Cases/proposing_advances_and_is_idempotent.rs"]
pub mod proposing_advances_and_is_idempotent;

#[path = "Cases/promoting_needs_admission_and_writes_the_kind.rs"]
pub mod promoting_needs_admission_and_writes_the_kind;

#[path = "Cases/splitting_sessions_is_deterministic.rs"]
pub mod splitting_sessions_is_deterministic;

#[path = "Cases/triage_ignores_every_unclaimed_motif.rs"]
pub mod triage_ignores_every_unclaimed_motif;
