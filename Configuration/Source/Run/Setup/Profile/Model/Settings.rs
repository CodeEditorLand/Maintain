//! # Run::Setup::Profile::Model::Settings: the run settings of a profile
//!
//! ## Contract
//!
//! - `Fn(Profile:&Profile) -> RunProfileConfig`: return the profile's
//!   `RunConfig` when present, else a fresh default with `HotReload` and
//!   `Watch` true, `LiveReloadPort` `3001` and `Features: None`.
//! - `MUST` build the default per call rather than share one value (mechanism:
//!   the `unwrap_or` closure constructs a new `Struct`).
//! - `MUST` use `3001` as the default live-reload port (mechanism: the struct
//!   literal).
//!
//! ## Limits
//!
//! - Does not validate a declared `RunConfig`; it is returned unchanged,
//!   including a zero port.
//! - Does not read the default from
//!   `Run::Values::Fallback::Port::DefaultLiveReloadPort`; the literal `3001`
//!   is repeated here.

/// The run settings of one profile, or the defaults.
pub fn Fn(Profile:&Profile) -> RunProfileConfig {

	Profile.RunConfig.clone().unwrap_or({
		RunProfileConfig {
			Features:None,

			HotReload:true,

			LiveReloadPort:3001,

			Watch:true,
		}
	})
}

use crate::Run::Setup::Profile::Model::{
	Config::Struct as RunProfileConfig,
	Entry::Struct as Profile,
};
