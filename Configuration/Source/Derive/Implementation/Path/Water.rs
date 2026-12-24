//! # Derive::Implementation::Path::Water: the Water source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `GeneratedSurfaces`, `OverrideSurfaces`, `Route`, `RouteRecord`, `Rpc`, `WaterSummary`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod GeneratedSurfaces;

pub mod OverrideSurfaces;

pub mod Route;

pub mod RouteRecord;

pub mod Rpc;

pub mod WaterSummary;
