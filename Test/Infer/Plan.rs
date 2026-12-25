//! # Test::Infer::Plan: Plan cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `every_infer_hook_has_a_handler_arm`,
//!   `plan_derives_one_pending_step_per_infer_hook_in_order`,
//!   `run_folds_scan_to_ran_and_refuses_parse_when_rest_fails`,
//!   `settle_handler_digests_the_profile`,
//!   `verify_handler_reports_zero_diagnostics_without_a_store`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Plan/every_infer_hook_has_a_handler_arm.rs"]
pub mod every_infer_hook_has_a_handler_arm;

#[path = "Plan/plan_derives_one_pending_step_per_infer_hook_in_order.rs"]
pub mod plan_derives_one_pending_step_per_infer_hook_in_order;

#[path = "Plan/run_folds_scan_to_ran_and_refuses_parse_when_rest_fails.rs"]
pub mod run_folds_scan_to_ran_and_refuses_parse_when_rest_fails;

#[path = "Plan/settle_handler_digests_the_profile.rs"]
pub mod settle_handler_digests_the_profile;

#[path = "Plan/verify_handler_reports_zero_diagnostics_without_a_store.rs"]
pub mod verify_handler_reports_zero_diagnostics_without_a_store;
