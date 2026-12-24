//! # Test::Substitute::Plan: Plan cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `every_substitute_hook_has_a_handler_arm`, `plan_derives_one_pending_step_per_substitute_hook_in_order`, `run_folds_resolve_to_ran_and_refuses_contract_when_no_store`, `settle_handler_digests_the_service_key`, `verify_handler_reports_zero_diagnostics_without_a_store`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod every_substitute_hook_has_a_handler_arm;

pub mod plan_derives_one_pending_step_per_substitute_hook_in_order;

pub mod run_folds_resolve_to_ran_and_refuses_contract_when_no_store;

pub mod settle_handler_digests_the_service_key;

pub mod verify_handler_reports_zero_diagnostics_without_a_store;
