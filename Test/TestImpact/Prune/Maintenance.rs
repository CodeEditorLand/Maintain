//! # Test::TestImpact::Prune::Maintenance: test cache maintenance and prune-maintenance cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Prune_Maintenance_Except_Certificate_Predicate_Prunes_Retired_And_Keeps_Active`,
//!   `Prune_Maintenance_Except_Retires_Regenerate_Shard_Scenario_And_Certificate_Rows`,
//!   `Prune_Maintenance_Keeps_Active_Builtin_Scenario_Two_Output_Row`,
//!   `Prune_Maintenance_Prunes_Removed_Suites_And_Scenarios_And_Keeps_Active`,
//!   `Test_Cache_Maintain_Clears_Last_Prune_On_NoOp_Paths`,
//!   `Test_Cache_Maintain_Skips_Full_DryRun_And_Deferred_Plans`,
//!   `Unchanged_Test_Shard_Run_Does_Not_Maintain_Cache`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Maintenance/Prune_Maintenance_Except_Certificate_Predicate_Prunes_Retired_And_Keeps_Active.rs"]
pub mod Prune_Maintenance_Except_Certificate_Predicate_Prunes_Retired_And_Keeps_Active;

#[path = "Maintenance/Prune_Maintenance_Except_Retires_Regenerate_Shard_Scenario_And_Certificate_Rows.rs"]
pub mod Prune_Maintenance_Except_Retires_Regenerate_Shard_Scenario_And_Certificate_Rows;

#[path = "Maintenance/Prune_Maintenance_Keeps_Active_Builtin_Scenario_Two_Output_Row.rs"]
pub mod Prune_Maintenance_Keeps_Active_Builtin_Scenario_Two_Output_Row;

#[path = "Maintenance/Prune_Maintenance_Prunes_Removed_Suites_And_Scenarios_And_Keeps_Active.rs"]
pub mod Prune_Maintenance_Prunes_Removed_Suites_And_Scenarios_And_Keeps_Active;

#[path = "Maintenance/Test_Cache_Maintain_Clears_Last_Prune_On_NoOp_Paths.rs"]
pub mod Test_Cache_Maintain_Clears_Last_Prune_On_NoOp_Paths;

#[path = "Maintenance/Test_Cache_Maintain_Skips_Full_DryRun_And_Deferred_Plans.rs"]
pub mod Test_Cache_Maintain_Skips_Full_DryRun_And_Deferred_Plans;

#[path = "Maintenance/Unchanged_Test_Shard_Run_Does_Not_Maintain_Cache.rs"]
pub mod Unchanged_Test_Shard_Run_Does_Not_Maintain_Cache;
