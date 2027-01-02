//! # Test::VerifyCacheGc::Prune: prune healing, accounting and snapshot cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Last_Prune_And_Invalidated_Snapshots_Track_Pending_Invalidations`,
//!   `Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded`,
//!   `Prune_Per_Namespace_Failed_Accounting_Sums_Across_Namespaces`,
//!   `Prune_Reports_Per_Namespace_Failed_Evictions`,
//!   `Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Prune/Last_Prune_And_Invalidated_Snapshots_Track_Pending_Invalidations.rs"]
pub mod Last_Prune_And_Invalidated_Snapshots_Track_Pending_Invalidations;

#[path = "Prune/Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded.rs"]
pub mod Prune_Heals_Corrupt_Report_Rows_Prunes_Stale_Keeps_Sections_And_Is_Bounded;

#[path = "Prune/Prune_Per_Namespace_Failed_Accounting_Sums_Across_Namespaces.rs"]
pub mod Prune_Per_Namespace_Failed_Accounting_Sums_Across_Namespaces;

#[path = "Prune/Prune_Reports_Per_Namespace_Failed_Evictions.rs"]
pub mod Prune_Reports_Per_Namespace_Failed_Evictions;

#[path = "Prune/Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired.rs"]
pub mod Scenario_Manifest_And_Certificate_Manifest_Keep_Active_Prune_Retired;
