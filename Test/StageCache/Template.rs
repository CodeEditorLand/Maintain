//! # Test::StageCache::Template: Template stage-cache cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `TemplateProfilesCacheIsIncrementalPerOutputAndEquivalent`, `TemplateProjectionsCacheColdWarmAndRepair`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Template/TemplateProfilesCacheIsIncrementalPerOutputAndEquivalent.rs"]
pub mod TemplateProfilesCacheIsIncrementalPerOutputAndEquivalent;

#[path = "Template/TemplateProjectionsCacheColdWarmAndRepair.rs"]
pub mod TemplateProjectionsCacheColdWarmAndRepair;
