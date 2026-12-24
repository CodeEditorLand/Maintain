//! # Test::Export::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `distribution_script_verbs_are_declared`, `every_export_hook_has_a_handler_arm`, `every_hook_resolves_to_a_handler`, `package_digests_the_bundle_or_refuses_its_absence`, `package_verifies_configured_distribution_settings`, `run_folds_the_first_two_steps_to_ran`, `run_refuses_unknown_export_hook_by_name`, `settle_handler_digests_the_profile`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod distribution_script_verbs_are_declared;

pub mod every_export_hook_has_a_handler_arm;

pub mod every_hook_resolves_to_a_handler;

pub mod package_digests_the_bundle_or_refuses_its_absence;

pub mod package_verifies_configured_distribution_settings;

pub mod run_folds_the_first_two_steps_to_ran;

pub mod run_refuses_unknown_export_hook_by_name;

pub mod settle_handler_digests_the_profile;
