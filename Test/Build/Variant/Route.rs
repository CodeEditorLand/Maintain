//! # Test::Build::Variant::Route: Route cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `ApplyShellCarriesLandRoute`,
//!   `CanonicalRouteAcceptsIDsAndPresets`, `RouteTableMatchesSkyShellTable`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Route/ApplyShellCarriesLandRoute.rs"]
pub mod ApplyShellCarriesLandRoute;

#[path = "Route/CanonicalRouteAcceptsIDsAndPresets.rs"]
pub mod CanonicalRouteAcceptsIDsAndPresets;

#[path = "Route/RouteTableMatchesSkyShellTable.rs"]
pub mod RouteTableMatchesSkyShellTable;
