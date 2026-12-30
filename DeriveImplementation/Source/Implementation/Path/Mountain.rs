//! # DeriveImplementation::Implementation::Path::Mountain: the Mountain source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `DispatchMatch`, `EffectClaims`,
//!   `HandlerRegistry`, `InvokeCommand`, `RoutePresets`, `Tile`, `TrackModel`,
//!   `TransportManifest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Mountain/DispatchMatch.rs"]
pub mod DispatchMatch;

#[path = "Mountain/EffectClaims.rs"]
pub mod EffectClaims;

#[path = "Mountain/HandlerRegistry.rs"]
pub mod HandlerRegistry;

#[path = "Mountain/InvokeCommand.rs"]
pub mod InvokeCommand;

#[path = "Mountain/RoutePresets.rs"]
pub mod RoutePresets;

#[path = "Mountain/Tile.rs"]
pub mod Tile;

#[path = "Mountain/TrackModel.rs"]
pub mod TrackModel;

#[path = "Mountain/TransportManifest.rs"]
pub mod TransportManifest;
