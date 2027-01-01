//! # DeriveImplementation::Implementation::Path::Routes::WindRoute: The authored Common route table projected to Wind presets.
//!
//! ## Contract
//!
//! - `Const`: the authored Common route table (`Common::Domain::Route::Routes`)
//!   whose `All_Presets` the generated Wind route-preset projection renders.
//!
//! ## Limits
//!
//! - One leaf of `DeriveImplementation::Implementation::Path::Routes`; the
//!   parent module owns the shared contract.

/// The authored Common route table for Wind's route presets.
pub const Const: &str =
	"Element/Common/Configuration/Source/Domain/Route/Routes.rs";
