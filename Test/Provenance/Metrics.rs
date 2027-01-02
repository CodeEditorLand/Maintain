//! # Test::Provenance::Metrics: certificate outcome cache, report and pipeline metric projection cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `CertificateOutcomeCacheFoldsPerShardMerkleRoots`,
//!   `PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot`,
//!   `PerformanceMetricsProjectFailedCertificateOutcomeRows`,
//!   `PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors`,
//!   `WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Metrics/CertificateOutcomeCacheFoldsPerShardMerkleRoots.rs"]
pub mod CertificateOutcomeCacheFoldsPerShardMerkleRoots;

#[path = "Metrics/PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot.rs"]
pub mod PerformanceMetricsFoldRetiredShardStageRowsWithEmptyRoot;

#[path = "Metrics/PerformanceMetricsProjectFailedCertificateOutcomeRows.rs"]
pub mod PerformanceMetricsProjectFailedCertificateOutcomeRows;

#[path = "Metrics/PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors.rs"]
pub mod PipelineRowDetailTextProjectsShardRootsOutcomesAndCertificateCollectors;

#[path = "Metrics/WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections.rs"]
pub mod WatchAndPipelineReportImpactAlignsWithShardAndCertificateProjections;
