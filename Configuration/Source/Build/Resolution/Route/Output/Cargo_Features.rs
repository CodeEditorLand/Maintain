//! # Build::Resolution::Route::Output::Cargo_Features: compose one route profile's real Cargo feature list

/// Compose the real Cargo features for one route profile.
///
/// The canonical order is: the Reactor umbrella when `Reactor`, the caller or
/// profile supplied `CargoFeatures`, the route preset's gates,
/// `RestReactorBuild` when a Rest-kind (`Browser`/`Node`) profile is a Reactor
/// variation, then `DevLog` for a debug profile. Duplicates are dropped while
/// preserving first occurrence, so a supplied feature is never repeated by the
/// route, Rest or debug gates. Both `Maintain Build` and the generated profile
/// matrix read this one composition.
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
	let Route = super::Features::Fn(LandRoot, Preset)
		.map_err(|Cause| Cause.to_string())?;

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
		&Route,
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
		Descriptor.Route_Features,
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

/// Pure composition over an already-resolved route feature list.
fn Compose(
	Reactor:bool,

	Rest_Kind:bool,

	Supplied:Option<&str>,

	Route:&[&str],

	DevLog:bool,
) -> Vec<String> {
	let mut Features:Vec<String> = Vec::new();

	if Reactor {
		Add(&mut Features, super::Features::Reactor_Umbrella);
	}

	if let Some(Supplied) = Supplied {
		for Feature in
			Supplied.split(',').map(str::trim).filter(|Each| !Each.is_empty())
		{
			Add(&mut Features, Feature);
		}
	}

	for Feature in Route {
		Add(&mut Features, Feature);
	}

	if Reactor && Rest_Kind {
		Add(&mut Features, super::Features::Rest_Reactor_Gate);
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
	use super::Compose;

	#[test]
	fn Reactor_Prepends_And_Supplied_Features_Are_Deduplicated() {
		let Features = Compose(
			true,
			false,
			Some(" ReactorBackend, Custom ,RouteWindow"),
			&["RouteWindow", "RouteIPC"],
			true,
		);

		assert_eq!(
			vec![
				"ReactorBackend".to_string(),
				"Custom".to_string(),
				"RouteWindow".to_string(),
				"RouteIPC".to_string(),
				"DevLog".to_string(),
			],
			Features
		);
	}

	#[test]
	fn Base_Profile_Keeps_Route_Order_And_DevLog() {
		let Features =
			Compose(false, false, None, &["RouteServer", "DevLog"], true);

		assert_eq!(
			vec!["RouteServer".to_string(), "DevLog".to_string()],
			Features
		);

		assert!(Compose(false, false, None, &[], false).is_empty());
	}

	#[test]
	fn Rest_Kind_Reactor_Adds_Rest_Gate_Before_DevLog() {
		let Features = Compose(true, true, None, &["RouteCocoon"], true);

		assert_eq!(
			vec![
				"ReactorBackend".to_string(),
				"RouteCocoon".to_string(),
				"RestReactorBuild".to_string(),
				"DevLog".to_string(),
			],
			Features
		);

		assert!(
			!Compose(true, false, None, &["RouteCocoon"], true)
				.contains(&"RestReactorBuild".to_string()),
			"Tauri/Electron reactor profiles never select the Rest gate"
		);

		assert!(
			!Compose(false, true, None, &["RouteCocoon"], true)
				.contains(&"RestReactorBuild".to_string()),
			"Rest base profiles stay non-Reactor"
		);
	}
}

use std::path::Path;
