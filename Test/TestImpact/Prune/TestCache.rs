//! # Test::TestImpact::Prune::TestCache: test cache prune and prune-except cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Test_Cache_Prune_Except_Applies_Suite_Predicate_And_Excluded_Namespace`,
//!   `Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner`,
//!   `Test_Cache_Prune_Preserves_AdHoc_Scenario_Rows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "TestCache/Test_Cache_Prune_Except_Applies_Suite_Predicate_And_Excluded_Namespace.rs"]
pub mod Test_Cache_Prune_Except_Applies_Suite_Predicate_And_Excluded_Namespace;

#[path = "TestCache/Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner.rs"]
pub mod Test_Cache_Prune_Heals_Corrupt_Removes_Stale_Suites_And_Invalidates_Cross_Owner;

#[path = "TestCache/Test_Cache_Prune_Preserves_AdHoc_Scenario_Rows.rs"]
pub mod Test_Cache_Prune_Preserves_AdHoc_Scenario_Rows;
