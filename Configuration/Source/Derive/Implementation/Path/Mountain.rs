//! # Derive::Implementation::Path::Mountain: the Mountain source paths
//!
//! ## Contract
//!
//! - `Schema index`: declares `DispatchMatch`, `EffectClaims`, `HandlerRegistry`, `InvokeCommand`, `Tile`, `TrackModel`, `TransportManifest`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DispatchMatch;

pub mod EffectClaims;

pub mod HandlerRegistry;

pub mod InvokeCommand;

pub mod Tile;

pub mod TrackModel;

pub mod TransportManifest;
