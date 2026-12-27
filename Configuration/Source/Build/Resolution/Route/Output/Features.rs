//! # Build::Resolution::Route::Output::Features: the real Cargo features a route profile selects

/// The Reactor/Proactor umbrella enabled by each generated `-reactor` profile
/// variation. It is deliberately not part of `Fn`: that function feeds the
/// route-only build-script fallback cfg emitter, which must not enable a Cargo
/// feature the caller did not pass.
pub const Reactor_Umbrella:&str = "ReactorBackend";

/// The suffix of the generated Reactor variation of every route profile.
pub const Reactor_Suffix:&str = "-reactor";

/// The Rest-side Reactor compile gate selected by a Rest-kind `-reactor`
/// profile. It is declared by `Element/Rest/Cargo.toml`, not by Mountain, and
/// is therefore never a route gate.
pub const Rest_Reactor_Gate:&str = "RestReactorBuild";

/// Whether a preset shell builds the Rest server tree (`Browser` or `Node`)
/// rather than the Tauri/Electron desktop path. This is the single shell
/// classification every generator, gate and build branch reads.
pub fn Is_Rest_Shell(Shell:&str) -> bool { matches!(Shell, "Browser" | "Node") }

/// The real Cargo features a route preset selects.
///
/// `None` or an empty preset is the reference build and selects all five route
/// gates. `DevLog` is selected separately by the route profile name so a debug
/// profile can enable it without a build-script profile-name guess.
///
/// # Errors
///
/// Returns `Enum::Refused` when the preset cannot be read or does not exist.
pub fn Fn(LandRoot:&Path, Preset_Name:Option<&str>) -> Type<Vec<&'static str>> {
	let Some(Name) = Preset_Name.filter(|Each| !Each.trim().is_empty()) else {
		return Ok(vec![
			"RouteServer",
			"RouteWindow",
			"RouteEmbedded",
			"RouteIPC",
			"RouteCocoon",
		]);
	};

	let Preset = Preset_Row(LandRoot, Name)?.ok_or_else(|| {
		Enum::Refused(format!("no route preset `{Name}` for route features"))
	})?;

	let mut Out:Vec<&'static str> = Vec::new();

	// One route-gate policy: the descriptor invariants evaluate the same pure
	// predicate at compile time, so the generated table and the source table
	// cannot drift apart.
	for Gate in [
		"RouteServer",
		"RouteWindow",
		"RouteEmbedded",
		"RouteIPC",
		"RouteCocoon",
	] {
		if crate::Build::Resolution::Profile_Descriptor::Invariants::Route_Gate_Selected(
			&Preset.Shell,
			&Preset.Workbench,
			&Preset.ExtensionHost,
			&Preset.Transport,
			Gate,
		) {
			Out.push(Gate);
		}
	}

	Ok(Out)
}

/// Whether a route profile name selects the `DevLog` Cargo feature.
pub fn DevLog(Profile:&str) -> bool {
	crate::Configuration::Profile::Kind::Is_Debug(Profile)
}

/// Whether a real route Cargo feature is active for the running build script.
pub fn Active() -> bool {
	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"]
		.iter()
		.any(|Feature| {
			std::env::var(format!("CARGO_FEATURE_{}", Feature.to_uppercase()))
				.is_ok()
		})
}

/// Whether the real `DevLog` Cargo feature is active for the running build
/// script.
pub fn DevLog_Active() -> bool { std::env::var("CARGO_FEATURE_DEVLOG").is_ok() }

use std::path::Path;

use crate::{
	Build::Resolution::Route::Preset::Preset_Row::Fn as Preset_Row,
	Runtime::Error::{Enum, Result::Type},
};
