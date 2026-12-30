//! # Test::Documentation::Documentation::Publish: Publish cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `PublishAggregateLinksMatchIndex`,
//!   `PublishCrossVerifiesAllTrees`, `PublishGcPrunesStaleManifests`,
//!   `PublishHostMapsAggregateAndElements`,
//!   `PublishManifestVerifiesLayoutHeadersAndHashes`,
//!   `PublishRepairFixesExtraFilesAndTamper`, `PublishRepairSharedMetadata`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Publish/PublishAggregateLinksMatchIndex.rs"]
pub mod PublishAggregateLinksMatchIndex;

#[path = "Publish/PublishCrossVerifiesAllTrees.rs"]
pub mod PublishCrossVerifiesAllTrees;

#[path = "Publish/PublishHostMapsAggregateAndElements.rs"]
pub mod PublishHostMapsAggregateAndElements;

#[path = "Publish/PublishGcPrunesStaleManifests.rs"]
pub mod PublishGcPrunesStaleManifests;

#[path = "Publish/PublishManifestVerifiesLayoutHeadersAndHashes.rs"]
pub mod PublishManifestVerifiesLayoutHeadersAndHashes;

#[path = "Publish/PublishRepairFixesExtraFilesAndTamper.rs"]
pub mod PublishRepairFixesExtraFilesAndTamper;

#[path = "Publish/PublishRepairSharedMetadata.rs"]
pub mod PublishRepairSharedMetadata;
