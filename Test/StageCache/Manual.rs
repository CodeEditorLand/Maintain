//! # Test::StageCache::Manual: Manual stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ManualRunCachesColdWarmAndExplainsChanges`, `ManualRunIsIncrementalPerPageAndEquivalent`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manual/ManualRunCachesColdWarmAndExplainsChanges.rs"]
pub mod ManualRunCachesColdWarmAndExplainsChanges;

#[path = "Manual/ManualRunIsIncrementalPerPageAndEquivalent.rs"]
pub mod ManualRunIsIncrementalPerPageAndEquivalent;
