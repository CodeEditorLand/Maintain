//! # Test::Documentation::Documentation::Publish: Publish cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `PublishAggregateLinksMatchIndex`,
//!   `PublishAggregateEmpty`, `PublishAggregateMissingHeaders`,
//!   `PublishCrossMetrics`, `PublishCrossVerifiesAllTrees`,
//!   `PublishAggregateCachePolicy`, `PublishGcPrunesStaleManifests`,
//!   `PublishGcPrunesInvalidManifests`,
//!   `PublishHostMapsAggregateAndElements`,
//!   `PublishHeaderCachePolicy`,
//!   `PublishManifestVerifiesLayoutHeadersAndHashes`,
//!   `PublishRepairFixesExtraFilesAndTamper`,
//!   `PublishRepairBuilderFailure`, `PublishRepairMissingAndCacheArtifact`,
//!   `PublishRepairSharedMetadata`, `PublishRepairSharedMetadataFailure`,
//!   `PublishVerifyLayoutEdgeCases`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Publish/PublishAggregateLinksMatchIndex.rs"]
pub mod PublishAggregateLinksMatchIndex;

#[path = "Publish/PublishAggregateEmpty.rs"]
pub mod PublishAggregateEmpty;

#[path = "Publish/PublishAggregateMissingHeaders.rs"]
pub mod PublishAggregateMissingHeaders;

#[path = "Publish/PublishAggregateCachePolicy.rs"]
pub mod PublishAggregateCachePolicy;

#[path = "Publish/PublishCrossMetrics.rs"]
pub mod PublishCrossMetrics;

#[path = "Publish/PublishCrossVerifiesAllTrees.rs"]
pub mod PublishCrossVerifiesAllTrees;

#[path = "Publish/PublishHostMapsAggregateAndElements.rs"]
pub mod PublishHostMapsAggregateAndElements;

#[path = "Publish/PublishGcPrunesStaleManifests.rs"]
pub mod PublishGcPrunesStaleManifests;

#[path = "Publish/PublishGcPrunesInvalidManifests.rs"]
pub mod PublishGcPrunesInvalidManifests;

#[path = "Publish/PublishHeaderCachePolicy.rs"]
pub mod PublishHeaderCachePolicy;

#[path = "Publish/PublishManifestVerifiesLayoutHeadersAndHashes.rs"]
pub mod PublishManifestVerifiesLayoutHeadersAndHashes;

#[path = "Publish/PublishRepairFixesExtraFilesAndTamper.rs"]
pub mod PublishRepairFixesExtraFilesAndTamper;

#[path = "Publish/PublishRepairBuilderFailure.rs"]
pub mod PublishRepairBuilderFailure;

#[path = "Publish/PublishRepairMissingAndCacheArtifact.rs"]
pub mod PublishRepairMissingAndCacheArtifact;

#[path = "Publish/PublishRepairSharedMetadata.rs"]
pub mod PublishRepairSharedMetadata;

#[path = "Publish/PublishRepairSharedMetadataFailure.rs"]
pub mod PublishRepairSharedMetadataFailure;

#[path = "Publish/PublishVerifyLayoutEdgeCases.rs"]
pub mod PublishVerifyLayoutEdgeCases;
