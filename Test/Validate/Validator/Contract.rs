//! # Test::Validate::Validator::Contract: contract, defines, runtime, session and configuration validator tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `bundle_dce_flags_markers_and_budgets_in_built_assets`,
//!   `defines_flags_forbidden_client_environment_reads_and_missing_define_owners`,
//!   `dto_contracts_accepts_minimal_manifest_and_flags_structural_violations`,
//!   `runtime_ts_flags_runtime_parser_calls_and_client_imports`,
//!   `session_scope_requires_registered_scope_usage_and_flags_unregistered_maps`,
//!   `tauri_configuration_workspace_inheritance_requires_default_features_false`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Contract/bundle_dce_flags_markers_and_budgets_in_built_assets.rs"]
pub mod bundle_dce_flags_markers_and_budgets_in_built_assets;

#[path = "Contract/defines_flags_forbidden_client_environment_reads_and_missing_define_owners.rs"]
pub mod defines_flags_forbidden_client_environment_reads_and_missing_define_owners;

#[path = "Contract/dto_contracts_accepts_minimal_manifest_and_flags_structural_violations.rs"]
pub mod dto_contracts_accepts_minimal_manifest_and_flags_structural_violations;

#[path = "Contract/runtime_ts_flags_runtime_parser_calls_and_client_imports.rs"]
pub mod runtime_ts_flags_runtime_parser_calls_and_client_imports;

#[path = "Contract/session_scope_requires_registered_scope_usage_and_flags_unregistered_maps.rs"]
pub mod session_scope_requires_registered_scope_usage_and_flags_unregistered_maps;

#[path = "Contract/tauri_configuration_workspace_inheritance_requires_default_features_false.rs"]
pub mod tauri_configuration_workspace_inheritance_requires_default_features_false;
