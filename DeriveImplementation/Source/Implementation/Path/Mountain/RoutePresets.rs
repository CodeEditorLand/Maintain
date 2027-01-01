//! # DeriveImplementation::Implementation::Path::Mountain::RoutePresets: The authored Common named route presets.
//!
//! ## Contract
//!
//! - `Const`: The authored named route presets in Common's `Domain::Route`,
//!   imported directly by Mountain's route lookups.
//!
//! ## Limits
//!
//! - One leaf of `DeriveImplementation::Implementation::Path::Mountain`; the
//!   parent module owns the shared contract.

/// The authored named route presets owned by Common.
pub const Const: &str =
	"Element/Common/Configuration/Source/Domain/Route/Presets.rs";
