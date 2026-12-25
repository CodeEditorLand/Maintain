//! # Test::Build::Variant::Environment: Environment cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `RouteEnvAcceptsRouteIDsAndPresets`,
//!   `RouteEnvMapsShellsToLandRouteAndCanonicalVariant`,
//!   `RouteEnvRefusesUnknownNamingKnown`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Environment/RouteEnvAcceptsRouteIDsAndPresets.rs"]
pub mod RouteEnvAcceptsRouteIDsAndPresets;

#[path = "Environment/RouteEnvMapsShellsToLandRouteAndCanonicalVariant.rs"]
pub mod RouteEnvMapsShellsToLandRouteAndCanonicalVariant;

#[path = "Environment/RouteEnvRefusesUnknownNamingKnown.rs"]
pub mod RouteEnvRefusesUnknownNamingKnown;
