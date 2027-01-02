//! # Test::Watch::Report: watch prune, report projection and JSONL ordering cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `WatchAndPipelineReportsProjectShardProvenanceAndCertificateOutcomes`,
//!   `WatchPlanAndReportProjectImpactClosureAndVerificationPrune`,
//!   `WatchPruneLeavesOwnedNamespacesToTheirOwnPasses`,
//!   `WatchPruneRetiresStaleStageCheckpointsInOnePass`,
//!   `WatchReportJSONLOrdersObservabilityImpactAndVerificationRows`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Report/WatchAndPipelineReportsProjectShardProvenanceAndCertificateOutcomes.rs"]
pub mod WatchAndPipelineReportsProjectShardProvenanceAndCertificateOutcomes;

#[path = "Report/WatchPlanAndReportProjectImpactClosureAndVerificationPrune.rs"]
pub mod WatchPlanAndReportProjectImpactClosureAndVerificationPrune;

#[path = "Report/WatchPruneLeavesOwnedNamespacesToTheirOwnPasses.rs"]
pub mod WatchPruneLeavesOwnedNamespacesToTheirOwnPasses;

#[path = "Report/WatchPruneRetiresStaleStageCheckpointsInOnePass.rs"]
pub mod WatchPruneRetiresStaleStageCheckpointsInOnePass;

#[path = "Report/WatchReportJSONLOrdersObservabilityImpactAndVerificationRows.rs"]
pub mod WatchReportJSONLOrdersObservabilityImpactAndVerificationRows;
