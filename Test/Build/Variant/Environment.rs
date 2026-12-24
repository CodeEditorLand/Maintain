//! # Test::Build::Variant::Environment: Environment cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RouteEnvAcceptsRouteIDsAndPresets`, `RouteEnvMapsShellsToLandRouteAndCanonicalVariant`, `RouteEnvRefusesUnknownNamingKnown`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod RouteEnvAcceptsRouteIDsAndPresets;

pub mod RouteEnvMapsShellsToLandRouteAndCanonicalVariant;

pub mod RouteEnvRefusesUnknownNamingKnown;
