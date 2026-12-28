//! # Build::Resolution::Route::Output::Cargo_Features: compose one route profile's real Cargo feature list

/// Compose the Cargo features for one route profile.
///
/// Every flavor and both plans share one unified feature core. The canonical
/// order is: `FeatureCore` always, the caller or profile supplied
/// `CargoFeatures`, the `ReactorBackend` plan umbrella when `Reactor`,
/// `RestReactorBuild` when a Rest-kind (`Browser`/`Node`) profile is a Reactor
/// variation, then `DebugREPL` and `DevLog` for a Mountain debug profile.
/// Every Mountain debug profile is runtime-probed, so the Rust DebugREPL
/// control plane is part of its composition. `DebugREPL` is a Mountain-only
/// feature (`Element/Rest/Cargo.toml` does not declare it and Rest compiles no
/// DebugREPL code), so a Rest-kind (`Browser`/`Node`) debug profile composes
/// only `DevLog` and never claims `DebugREPL`. Release profiles select
/// neither. Duplicates are dropped while preserving first occurrence, so a
/// supplied feature is never repeated by the plan, Rest or debug gates. Flavor
/// differences come from the generated profile/flavor/shell/transport
/// adapters, not from the compiled feature list. Both `Maintain Build` and the
/// generated profile matrix read this one composition.
///
/// Air is a separate sidecar binary, so its features are composed by
/// `Air_Features` into the profile's `AirFeatures` environment key instead of
/// Mountain's `CargoFeatures`: desktop `-reactor` profiles select
/// `ReactorIndexing`; base and Rest-kind profiles select none.
///
/// # Errors
///
/// Returns a message when the route preset cannot be read or does not exist.
pub fn Fn(
	LandRoot:&Path,

	Profile:&str,

	Preset:Option<&str>,

	Reactor:bool,

	Supplied:Option<&str>,
) -> Result<Vec<String>, String> {

	let Rest_Kind = match Preset {
		Some(Name) => {
			crate::Build::Resolution::Route::Preset::Is_Server_Shell::Fn(
				LandRoot, Name,
			)
			.map_err(|Cause| Cause.to_string())?
		},

		None => false,
	};

	Ok(Compose(
		Reactor,

		Rest_Kind,

		Supplied,

		super::Features::Debug_REPL(Profile),

		super::Features::DevLog(Profile),
	))
}

/// Compose the features for a generated descriptor without re-reading the
/// route tables. `Supplied` still wins its position after the Reactor
/// umbrella and before the preset gates, exactly as `Fn` composes them.
pub fn From_Descriptor(
	Descriptor:&crate::Build::Resolution::Profile_Descriptor::Descriptor,

	Supplied:Option<&str>,
) -> Vec<String> {

	Compose(
		Descriptor.Reactor,

		super::Features::Is_Rest_Shell(Descriptor.Shell),

		Supplied,

		// The descriptor has no separate DebugREPL flag: every debug profile
		// (DevLog) is runtime-probed. Compose keeps DebugREPL Mountain-only,
		// so Rest-kind debug descriptors never claim it.
		Descriptor.DevLog,

		Descriptor.DevLog,
	)
}

/// The features in `Features` that the Rest crate declares in its own
/// `[features]` table. A Rest-kind profile's generated alias targets `-p Rest`
/// with only these; Mountain-only route and Reactor features never reach the
/// Rest compiler.
///
/// # Errors
///
/// Returns a message when the Rest manifest cannot be read or parsed.
pub fn Rest_Features(
	LandRoot:&Path,

	Features:&[String],
) -> Result<Vec<String>, String> {

	let At = LandRoot.join("Element/Rest/Cargo.toml");

	let Text = std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Value:toml::Value = toml::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Table = Value
		.get("features")
		.and_then(toml::Value::as_table)
		.ok_or_else(|| format!("{}: missing [features] table", At.display()))?;

	Ok(Features
		.iter()
		.filter(|Feature| {
			Feature.as_str() != "default"
				&& Table.contains_key(Feature.as_str())
		})
		.cloned()
		.collect())
}

/// Compose the Air sidecar's Cargo features for one profile.
///
/// Desktop `-reactor` profiles (non-Rest shells) select
/// `ReactorIndexing`; Rest-kind profiles never build or spawn Air; base
/// profiles leave Air on its legacy path. `Supplied` is an explicit
/// `AirFeatures` override and follows the same comma-separated,
/// deduplicated rules as the Mountain feature list.
pub fn Air_Features(
	Reactor:bool,

	Rest_Kind:bool,

	Supplied:Option<&str>,
) -> Vec<String> {

	let mut Features:Vec<String> = Vec::new();

	if let Some(Supplied) = Supplied {
		for Feature in
			Supplied.split(',').map(str::trim).filter(|Each| !Each.is_empty())

		{
			Add(&mut Features, Feature);
		}
	}

	if Reactor && !Rest_Kind {
		Add(&mut Features, super::Features::Air_Reactor_Gate);
	}

	Features
}

/// Pure composition over an already-resolved route feature list.
fn Compose(
	Reactor:bool,

	Rest_Kind:bool,

	Supplied:Option<&str>,

	Debug_REPL:bool,

	DevLog:bool,
) -> Vec<String> {

	let mut Features:Vec<String> = Vec::new();

	Add(&mut Features, super::Features::Core_Feature);

	if let Some(Supplied) = Supplied {
		for Feature in
			Supplied.split(',').map(str::trim).filter(|Each| !Each.is_empty())

		{
			Add(&mut Features, Feature);
		}
	}

	if Reactor {
		Add(&mut Features, super::Features::Reactor_Umbrella);
	}

	if Reactor && Rest_Kind {
		Add(&mut Features, super::Features::Rest_Reactor_Gate);
	}

	// `DebugREPL` is declared only by Mountain; Rest-kind (Browser/Node)
	// debug profiles must not claim a feature their Cargo package does not
	// define. `Rest_Features` would strip it from the alias, but the
	// descriptor/pairing parity list must stay truthful too.
	if Debug_REPL && !Rest_Kind {
		Add(&mut Features, "DebugREPL");
	}

	if DevLog {
		Add(&mut Features, "DevLog");
	}

	Features
}

/// Append `Feature` unless it is already present.
fn Add(Features:&mut Vec<String>, Feature:&str) {

	if !Features.iter().any(|Known| Known == Feature) {
		Features.push(Feature.to_string());
	}
}

#[cfg(test)]
mod Tests {
	use super::{Air_Features, Compose};

	#[test]
	fn Core_Is_First_And_Supplied_Features_Are_Deduplicated() {
		let Features = Compose(
			true,

			false,

			Some(" FeatureCore, Custom ,ReactorBackend"),

			true,

			true,
		);

		assert_eq!(
			vec![
				"FeatureCore".to_string(),

				"Custom".to_string(),

				"ReactorBackend".to_string(),

				"DebugREPL".to_string(),

				"DevLog".to_string(),
			],

			Features
		);
	}

	#[test]
	fn Base_Profile_Composes_Core_DebugREPL_And_DevLog() {
		let Features = Compose(false, false, None, true, true);

		assert_eq!(
			vec![
				"FeatureCore".to_string(),

				"DebugREPL".to_string(),

				"DevLog".to_string(),
			],

			Features
		);

		assert_eq!(
			vec!["FeatureCore".to_string()],

			Compose(false, false, None, false, false)
		);
	}

	#[test]
	fn Rest_Kind_Reactor_Adds_Rest_Gate_Before_DevLog() {
		let Features = Compose(true, true, None, true, true);

		assert_eq!(
			vec![
				"FeatureCore".to_string(),

				"ReactorBackend".to_string(),

				"RestReactorBuild".to_string(),

				"DevLog".to_string(),
			],

			Features
		);

		assert!(
			!Compose(true, true, None, true, true)
				.contains(&"DebugREPL".to_string()),

			"Rest-kind debug profiles never claim Mountain-only DebugREPL"
		);

		assert!(
			!Compose(true, false, None, true, true)
				.contains(&"RestReactorBuild".to_string()),

			"Tauri/Electron reactor profiles never select the Rest gate"
		);

		assert!(
			!Compose(false, true, None, true, true)
				.contains(&"RestReactorBuild".to_string()),

			"Rest base profiles stay non-Reactor"
		);
	}

	#[test]
	fn Debug_Profiles_Include_DebugREPL_And_Release_Profiles_Never_Do() {
		for Profile in [
			"debug",

			"debug-bundled-reactor",

			"debug-electron",

			"debug-electron-reactor",
		] {
			let Debug_REPL = super::super::Features::Debug_REPL(Profile);

			assert!(Debug_REPL, "{Profile} is runtime-probed");

			let Features = Compose(
				Profile.ends_with("-reactor"),

				false,

				None,

				Debug_REPL,

				super::super::Features::DevLog(Profile),
			);

			assert!(
				Features.contains(&"DebugREPL".to_string()),

				"{Profile} selects DebugREPL so the REPL probes can drive it"
			);
		}

		for Profile in [
			"debug-browser-bundled",

			"debug-browser-bundled-reactor",

			"debug-grove-web",

			"debug-grove-web-reactor",

			"debug-headless",

			"debug-headless-reactor",

			"debug-server-node",

			"debug-server-node-reactor",
		] {
			let Rest_Kind = Profile.contains("browser-bundled")

				|| Profile.contains("grove-web")

				|| Profile.contains("headless")

				|| Profile.contains("server-node");

			assert!(Rest_Kind, "{Profile} is a Rest-kind debug profile");

			let Features = Compose(
				Profile.ends_with("-reactor"),

				Rest_Kind,

				None,

				super::super::Features::Debug_REPL(Profile),

				super::super::Features::DevLog(Profile),
			);

			assert!(
				!Features.contains(&"DebugREPL".to_string()),

				"{Profile} must not claim Mountain-only DebugREPL"
			);

			assert!(
				Features.contains(&"DevLog".to_string()),

				"{Profile} keeps DevLog"
			);
		}

		for Profile in [
			"production",

			"production-bundled-reactor",

			"release-electron",

			"web-browser",

			"oxc-bundle",
		] {
			let Features = Compose(
				Profile.ends_with("-reactor"),

				Profile.contains("web-browser"),

				None,

				super::super::Features::Debug_REPL(Profile),

				super::super::Features::DevLog(Profile),
			);

			assert!(
				!Features.contains(&"DebugREPL".to_string()),

				"{Profile} never carries the research-preview DebugREPL gate"
			);
		}
	}

	#[test]
	fn Desktop_Reactor_Profiles_Select_Air_Reactor_Indexing() {
		assert_eq!(
			vec!["ReactorIndexing".to_string()],

			Air_Features(true, false, None),

			"desktop -reactor profiles compile the Air ReactorIndexer"
		);

		assert!(
			Air_Features(false, false, None).is_empty(),

			"base profiles keep the legacy Air indexing path"
		);

		assert!(
			Air_Features(true, true, None).is_empty(),

			"Rest-kind -reactor profiles build no Air sidecar"
		);

		assert_eq!(
			vec!["ReactorIndexing".to_string(), "Custom".to_string()],

			Air_Features(true, false, Some(" ReactorIndexing, Custom ,")),

			"explicit AirFeatures are trimmed and deduplicated"
		);
	}
}

use std::path::Path;
