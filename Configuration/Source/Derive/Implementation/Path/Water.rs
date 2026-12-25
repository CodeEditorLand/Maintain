//! # Derive::Implementation::Path::Water: the Water source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `GeneratedSurfaces`, `OverrideSurfaces`, `Route`,
//!   `RouteRecord`, `RPC`, `WaterSummary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Water/GeneratedSurfaces.rs"]
pub mod GeneratedSurfaces;

#[path = "Water/OverrideSurfaces.rs"]
pub mod OverrideSurfaces;

#[path = "Water/Route.rs"]
pub mod Route;

#[path = "Water/RouteRecord.rs"]
pub mod RouteRecord;

#[path = "Water/RPC.rs"]
pub mod RPC;

#[path = "Water/WaterSummary.rs"]
pub mod WaterSummary;
