//! # Test::Substitute::Plan: Plan cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `every_substitute_hook_has_a_handler_arm`,
//!   `plan_derives_one_pending_step_per_substitute_hook_in_order`,
//!   `run_folds_resolve_to_ran_and_refuses_contract_when_no_store`,
//!   `settle_handler_digests_the_service_key`,
//!   `verify_handler_reports_zero_diagnostics_without_a_store`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Plan/every_substitute_hook_has_a_handler_arm.rs"]
pub mod every_substitute_hook_has_a_handler_arm;

#[path = "Plan/plan_derives_one_pending_step_per_substitute_hook_in_order.rs"]
pub mod plan_derives_one_pending_step_per_substitute_hook_in_order;

#[path = "Plan/run_folds_resolve_to_ran_and_refuses_contract_when_no_store.rs"]
pub mod run_folds_resolve_to_ran_and_refuses_contract_when_no_store;

#[path = "Plan/settle_handler_digests_the_service_key.rs"]
pub mod settle_handler_digests_the_service_key;

#[path = "Plan/verify_handler_reports_zero_diagnostics_without_a_store.rs"]
pub mod verify_handler_reports_zero_diagnostics_without_a_store;
