//! # Test::Watch::Run: Run_With stage, verification, test and dry-run cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `RunWithFailedVerificationStopsBeforeTestsAndReportsFailure`,
//!   `RunWithRunsOnlyPlannedStagesAndDryRunRunsNothing`,
//!   `RunWithStageErrorPropagatesBeforeVerificationAndTests`,
//!   `RunWithTestErrorPropagatesAfterVerification`,
//!   `RunWithUnchangedPlanSkipsLockAndExecutors`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Run/RunWithFailedVerificationStopsBeforeTestsAndReportsFailure.rs"]
pub mod RunWithFailedVerificationStopsBeforeTestsAndReportsFailure;

#[path = "Run/RunWithRunsOnlyPlannedStagesAndDryRunRunsNothing.rs"]
pub mod RunWithRunsOnlyPlannedStagesAndDryRunRunsNothing;

#[path = "Run/RunWithStageErrorPropagatesBeforeVerificationAndTests.rs"]
pub mod RunWithStageErrorPropagatesBeforeVerificationAndTests;

#[path = "Run/RunWithTestErrorPropagatesAfterVerification.rs"]
pub mod RunWithTestErrorPropagatesAfterVerification;

#[path = "Run/RunWithUnchangedPlanSkipsLockAndExecutors.rs"]
pub mod RunWithUnchangedPlanSkipsLockAndExecutors;
