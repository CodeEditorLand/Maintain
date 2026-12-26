//! # Build::Transaction::Mountain::Pipeline::Emit_Route_Features: Emit fallback `Route*` cfgs only when no real route feature is active

/// Emit the fallback route-gate cfgs for an unconfigured direct build.
///
/// Route profiles now select real Cargo features: the generated aliases and
/// `Maintain Build` pass `--features Route*` (and `DevLog` for debug profiles).
/// This fallback keeps a plain `cargo build`/`cargo test` whole when no route
/// feature is active: with no `LandPreset` it emits all five gates, and with a
/// `LandPreset` it emits the subset the preset needs. When any real route
/// feature is active, this module emits nothing so the Cargo feature set is the
/// single authority.
pub(crate) fn Fn(
	Directives:&mut Build,

	Environment:&bbtree::unsync::BBTreeMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {

	Directives.Watch_Env("LandPreset");

	if Features::Active() {
		return Ok(());
	}

	let LandRoot = crate::Runtime::Root::Fn::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Preset_Name =
		Environment.get("LandPreset").cloned().unwrap_or_default();

	let Preset = match Preset_Name.is_empty() {
		true => None,

		false => Some(Preset_Name.as_str()),
	};

	for Feature in Features::Fn(&LandRoot, Preset).map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)? {
		Directives.Cfg_Value("feature", Feature);
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Resolution::Route::Output::Features;
