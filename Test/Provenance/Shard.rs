//! # Test::Provenance::Shard: shard merkle roots, certificate outcomes, reports and bypass cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass`,
//!   `CertificateShardDigestTracksOnlyReferencedShardRoots`,
//!   `ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass`,
//!   `ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes`,
//!   `ShardProvenanceGateCheckAndVerificationMetricsAreObservable`,
//!   `ShardProvenanceReportsHandleAbsentAndUnreadableStore`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

// ---------------------------------------------------------------------------
// Shard-aware Merkle roots and per-shard verification
// ---------------------------------------------------------------------------

#[path = "Shard/CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass.rs"]
pub mod CertificateOutcomeRecheckBypassesCacheAndCollectorRecordsBypass;

#[path = "Shard/CertificateShardDigestTracksOnlyReferencedShardRoots.rs"]
pub mod CertificateShardDigestTracksOnlyReferencedShardRoots;

#[path = "Shard/ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass.rs"]
pub mod ProvenanceCheckCertificateOutcomeStaysUnrecordedUnderBypass;

#[path = "Shard/ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes.rs"]
pub mod ShardMerkleRootsAndVerificationReuseUnchangedShardOutcomes;

#[path = "Shard/ShardProvenanceGateCheckAndVerificationMetricsAreObservable.rs"]
pub mod ShardProvenanceGateCheckAndVerificationMetricsAreObservable;

#[path = "Shard/ShardProvenanceReportsHandleAbsentAndUnreadableStore.rs"]
pub mod ShardProvenanceReportsHandleAbsentAndUnreadableStore;
