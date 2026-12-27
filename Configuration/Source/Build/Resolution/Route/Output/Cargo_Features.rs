//! # Build::Resolution::Route::Output::Cargo_Features: compose one route profile's real Cargo feature list

/// Compose the real Cargo features for one route profile.
///
/// The canonical order is: the Reactor umbrella when `Reactor`, the caller or
/// profile supplied `CargoFeatures`, the route preset's gates, then `DevLog`
/// for a debug profile. Duplicates are dropped while preserving first
/// occurrence, so a supplied feature is never repeated by the route or debug
/// gates. Both `Maintain Build` and the generated profile matrix read this one
/// composition.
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

	Ok(Compose(Reactor, Supplied, &Route, super::Features::DevLog(Profile)))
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
		Supplied,
		Descriptor.Route_Features,
		Descriptor.DevLog,
	)
}

/// Pure composition over an already-resolved route feature list.
fn Compose(
	Reactor:bool,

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
		let Features = Compose(false, None, &["RouteServer", "DevLog"], true);

		assert_eq!(
			vec!["RouteServer".to_string(), "DevLog".to_string()],
			Features
		);

		assert!(Compose(false, None, &[], false).is_empty());
	}
}

use std::path::Path;
