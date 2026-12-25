//! # Test::Build::Route::Route: Route cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `MapsEveryConfiguredProfileAndOverlay`,
//!   `MapsOverlaysToRowsOrTierOnly`, `MapsRepresentativeRouteProfiles`,
//!   `ParsesTheSingleRouteRecordTables`,
//!   `ShellsAndRouteOfReadTheReflectedRouteShellFact`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Route/MapsEveryConfiguredProfileAndOverlay.rs"]
pub mod MapsEveryConfiguredProfileAndOverlay;

#[path = "Route/MapsOverlaysToRowsOrTierOnly.rs"]
pub mod MapsOverlaysToRowsOrTierOnly;

#[path = "Route/MapsRepresentativeRouteProfiles.rs"]
pub mod MapsRepresentativeRouteProfiles;

#[path = "Route/ParsesTheSingleRouteRecordTables.rs"]
pub mod ParsesTheSingleRouteRecordTables;

#[path = "Route/ShellsAndRouteOfReadTheReflectedRouteShellFact.rs"]
pub mod ShellsAndRouteOfReadTheReflectedRouteShellFact;
