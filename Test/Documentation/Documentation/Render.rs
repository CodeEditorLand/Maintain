//! # Test::Documentation::Documentation::Render: Render cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RenderAggregateIndex`,
//!   `RenderColdWarmInputChange`, `RenderCrateCache`, `RenderCrateSingleCrate`,
//!   `RenderCrateTargets`, `RenderItemCache`, `RenderScheduleAffected`,
//!   `RenderSharedMetadataFallback`, `RenderSharedMetadataGc`,
//!   `RenderSingleTreeRerender`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Render/RenderAggregateIndex.rs"]
pub mod RenderAggregateIndex;

#[path = "Render/RenderColdWarmInputChange.rs"]
pub mod RenderColdWarmInputChange;

#[path = "Render/RenderCrateCache.rs"]
pub mod RenderCrateCache;

#[path = "Render/RenderCrateSingleCrate.rs"]
pub mod RenderCrateSingleCrate;

#[path = "Render/RenderCrateTargets.rs"]
pub mod RenderCrateTargets;

#[path = "Render/RenderItemCache.rs"]
pub mod RenderItemCache;

#[path = "Render/RenderScheduleAffected.rs"]
pub mod RenderScheduleAffected;

#[path = "Render/RenderSharedMetadataFallback.rs"]
pub mod RenderSharedMetadataFallback;

#[path = "Render/RenderSharedMetadataGc.rs"]
pub mod RenderSharedMetadataGc;

#[path = "Render/RenderSingleTreeRerender.rs"]
pub mod RenderSingleTreeRerender;
