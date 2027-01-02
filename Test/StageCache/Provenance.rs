//! # Test::StageCache::Provenance: Provenance stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ProvenanceWriteRunCachesColdWarmAndExplainsChanges`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Provenance/ProvenanceWriteRunCachesColdWarmAndExplainsChanges.rs"]
pub mod ProvenanceWriteRunCachesColdWarmAndExplainsChanges;
