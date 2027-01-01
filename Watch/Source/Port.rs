//! # Watch::Port: the live-reload port the provider serves on

/// The live-reload port when neither the flag nor the environment names one.
const DEFAULT: u16 = 8129;

/// The live-reload port: an explicit `--Port`, then `LiveReloadPort`, then
/// `8129`.
///
/// An empty or unparseable environment value falls back to the default, so a
/// stale shell variable cannot stop the provider from starting.
pub fn Fn(Flag: Option<u16>, From_Env: Option<&str>) -> u16 {

	Flag.or_else(|| {
		From_Env
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.and_then(|Each| Each.parse::<u16>().ok())
	})
	.unwrap_or(DEFAULT)
}
