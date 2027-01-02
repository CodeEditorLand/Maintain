//! # Test::Watch::Plan: watch plan mapping, bypass and projection cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `ChangedFilesMapToOnlyAffectedStagesShardsAndChecks`,
//!   `PlanAccessorsMatchStageWorkAndVerificationProjection`,
//!   `PlanBypassesCacheForFullFallbackAndFullSelection`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Plan/ChangedFilesMapToOnlyAffectedStagesShardsAndChecks.rs"]
pub mod ChangedFilesMapToOnlyAffectedStagesShardsAndChecks;

#[path = "Plan/PlanAccessorsMatchStageWorkAndVerificationProjection.rs"]
pub mod PlanAccessorsMatchStageWorkAndVerificationProjection;

#[path = "Plan/PlanBypassesCacheForFullFallbackAndFullSelection.rs"]
pub mod PlanBypassesCacheForFullFallbackAndFullSelection;
