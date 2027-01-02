//! # Test::Validate::Validator::Dependency: dependency graph validator tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `dependency_graph_classifies_test_scope_by_module_structure_and_integration_directory`,
//!   `dependency_graph_excludes_nested_workspace_member_from_parent_usage`,
//!   `dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Dependency/dependency_graph_classifies_test_scope_by_module_structure_and_integration_directory.rs"]
pub mod dependency_graph_classifies_test_scope_by_module_structure_and_integration_directory;

#[path = "Dependency/dependency_graph_excludes_nested_workspace_member_from_parent_usage.rs"]
pub mod dependency_graph_excludes_nested_workspace_member_from_parent_usage;

#[path = "Dependency/dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt.rs"]
pub mod dependency_graph_reports_unused_test_only_feature_workspace_and_legacy_debt;
