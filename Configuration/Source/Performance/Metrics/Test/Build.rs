//! # Performance::Metrics::Test::Build: build aggregation unit tests
//!
//! ## Contract
//!
//! - `Schema index`: declares `Build_Aggregates_Stage_Cache_Why_And_Fanout`,
//!   `Build_Projects_Documentation_Cache_Reuse_Why_And_Budgets`,
//!   `Build_Projects_Package_Copy_Stage_Reuse_Why_And_Budgets`,
//!   `Build_Projects_Package_Prune_Invalidated_And_Budgets`,
//!   `Build_Projects_Scan_Cache_Metrics_And_Savings_Projection`,
//!   `Build_Projects_Selection_And_Outcome_Reuse`,
//!   `Build_Projects_Test_Verification_Outcomes_And_Full_Release_Reporting`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Build_Aggregates_Stage_Cache_Why_And_Fanout;

pub mod Build_Projects_Documentation_Cache_Reuse_Why_And_Budgets;

pub mod Build_Projects_Package_Copy_Stage_Reuse_Why_And_Budgets;

pub mod Build_Projects_Package_Prune_Invalidated_And_Budgets;

pub mod Build_Projects_Scan_Cache_Metrics_And_Savings_Projection;

pub mod Build_Projects_Selection_And_Outcome_Reuse;

pub mod Build_Projects_Test_Verification_Outcomes_And_Full_Release_Reporting;
