//! # Test::Watch::Cycle: watch cycle run, impact, prune and snapshot cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `BypassCycleRunClearsSnapshotsAndReportsNullPrune`,
//!   `DryRunCycleLeavesSnapshotsAndMetricsUntouched`,
//!   `FailedCachedCycleClearsStalePruneSnapshotsAndReportsNull`,
//!   `SuccessfulBypassCycleReportsImpactWithoutPrune`,
//!   `SuccessfulChangedCyclePopulatesImpactPruneAndSnapshots`,
//!   `UnchangedCycleSkipsImpactPersistAndVerificationPrune`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cycle/BypassCycleRunClearsSnapshotsAndReportsNullPrune.rs"]
pub mod BypassCycleRunClearsSnapshotsAndReportsNullPrune;

#[path = "Cycle/DryRunCycleLeavesSnapshotsAndMetricsUntouched.rs"]
pub mod DryRunCycleLeavesSnapshotsAndMetricsUntouched;

#[path = "Cycle/FailedCachedCycleClearsStalePruneSnapshotsAndReportsNull.rs"]
pub mod FailedCachedCycleClearsStalePruneSnapshotsAndReportsNull;

#[path = "Cycle/SuccessfulBypassCycleReportsImpactWithoutPrune.rs"]
pub mod SuccessfulBypassCycleReportsImpactWithoutPrune;

#[path = "Cycle/SuccessfulChangedCyclePopulatesImpactPruneAndSnapshots.rs"]
pub mod SuccessfulChangedCyclePopulatesImpactPruneAndSnapshots;

#[path = "Cycle/UnchangedCycleSkipsImpactPersistAndVerificationPrune.rs"]
pub mod UnchangedCycleSkipsImpactPersistAndVerificationPrune;
