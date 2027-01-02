//! # Test::Validate::Validator::Ownership: ownership, topology and generator-registry validator tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `derivations_flags_missing_ledger_and_fact_problems`,
//!   `generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests`,
//!   `inventory_drift_flags_swallow_policy_and_directory_fence_drift`,
//!   `ownership_flags_declared_checked_in_output_missing_on_disk`,
//!   `workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Ownership/derivations_flags_missing_ledger_and_fact_problems.rs"]
pub mod derivations_flags_missing_ledger_and_fact_problems;

#[path = "Ownership/generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests.rs"]
pub mod generator_scripts_flags_maintained_generators_and_wrappers_and_skips_generated_and_tests;

#[path = "Ownership/inventory_drift_flags_swallow_policy_and_directory_fence_drift.rs"]
pub mod inventory_drift_flags_swallow_policy_and_directory_fence_drift;

#[path = "Ownership/ownership_flags_declared_checked_in_output_missing_on_disk.rs"]
pub mod ownership_flags_declared_checked_in_output_missing_on_disk;

#[path = "Ownership/workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift.rs"]
pub mod workspace_topology_audit_flags_export_tsconfig_cargo_member_and_workspace_dependency_drift;
