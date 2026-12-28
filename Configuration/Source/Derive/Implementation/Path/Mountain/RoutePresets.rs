//! # Derive::Implementation::Path::Mountain::RoutePresets: The authored Common named route presets.
//!
//! ## Contract
//!
//! - `Const`: The authored named route presets in Common's `Domain::Route`,
//!   re-exported by Mountain's `Route::Table::Presets`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Path::Mountain`; the parent module
//!   owns the shared contract.

/// The authored named route presets owned by Common.
pub(crate) const Const:&str =
	"Element/Common/Configuration/Source/Domain/Route/Presets.rs";
