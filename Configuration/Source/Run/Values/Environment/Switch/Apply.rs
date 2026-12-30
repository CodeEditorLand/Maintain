//! # Run::Values::Environment::Switch::Apply: apply the run switches to the child environment
//!
//! ## Contract
//!
//! - `Fn(Environment:&mut BBTreeMap<String, String>, HotReload:bool,
//!   Watch:bool, LiveReloadPort:u16)`: write `HOT_RELOAD`, `WATCH` and
//!   `LIVE_RELOAD_PORT` into the resolved environment, replacing any template,
//!   shell, profile or `--Env` value so the development server receives the
//!   flags the caller parsed.
//!
//! ## Limits
//!
//! - Does not validate the port; clap parses `LiveReloadPort` as a `u16`, and
//!   `Validate::Fn` still refuses `0`.
//! - Does not print; the caller owns the header and the environment summary.

/// Write the hot-reload, watch and live-reload-port switches into
/// `Environment`.
pub fn Fn(
	Environment:&mut BBTreeMap<String, String>,

	HotReload:bool,

	Watch:bool,

	LiveReloadPort:u16,
) {
	Environment.insert(
		crate::Run::Values::Fallback::Switch::HotReloadEnvironmentVariable::Const
			.to_string(),

		HotReload.to_string(),
	);

	Environment.insert(
		crate::Run::Values::Fallback::Switch::WatchEnvironmentVariable::Const
			.to_string(),
		Watch.to_string(),
	);

	Environment
		.insert(String::from("LIVE_RELOAD_PORT"), LiveReloadPort.to_string());
}

#[cfg(test)]
mod Tests {
	use bbtree::unsync::BBTreeMap;

	use super::*;

	/// The switches replace existing values and render booleans as
	/// `true`/`false`.
	#[test]
	fn AppliesSwitchesOverExistingEnvironment() {
		let mut Environment = BBTreeMap::new();

		Environment.insert(String::from("HOT_RELOAD"), String::from("true"));

		Environment.insert(String::from("WATCH"), String::from("true"));

		Environment
			.insert(String::from("LIVE_RELOAD_PORT"), String::from("3001"));

		Fn(&mut Environment, false, false, 4123);

		assert_eq!(Environment["HOT_RELOAD"], "false");

		assert_eq!(Environment["WATCH"], "false");

		assert_eq!(Environment["LIVE_RELOAD_PORT"], "4123");
	}
}
