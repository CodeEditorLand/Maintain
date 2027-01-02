//! # Test::StageCache::Registry: Registry projection stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RegistryProjectionPublishCachesColdWarmAndOutputChanges`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Registry/RegistryProjectionPublishCachesColdWarmAndOutputChanges.rs"]
pub mod RegistryProjectionPublishCachesColdWarmAndOutputChanges;
