//! # Run::Profile::Settings: the run settings of a profile
//!
//! ## What this is
//!
//! The run settings a profile declares, or the defaults when it declares
//! none.
//!
//! ## What it refuses
//!
//! - A zero port: an absent block takes the shipped port.
//! - A shared value: the default is built per call, not stored.

use crate::Run::Profile::{
	Config::Struct as RunProfileConfig,
	Entry::Struct as Profile,
};

/// The run settings of one profile, or the defaults.
pub fn Fn(Profile:&Profile) -> RunProfileConfig {
	Profile.RunConfig.clone().unwrap_or_else(|| {
		RunProfileConfig {
			HotReload:true,

			Watch:true,

			LiveReloadPort:3001,

			Features:None,
		}
	})
}
