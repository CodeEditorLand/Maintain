//! # Build::Resolution::Route::Output::Features: the real Cargo features a route profile selects

/// The Reactor/Proactor umbrella enabled by each generated `-reactor` profile
/// variation. It is deliberately not part of `Fn`: that function feeds the
/// route-only build-script fallback cfg emitter, which must not enable a Cargo
/// feature the caller did not pass.
pub const Reactor_Umbrella:&str = "ReactorBackend";

/// The suffix of the generated Reactor variation of every route profile.
pub const Reactor_Suffix:&str = "-reactor";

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

	if Preset.Workbench == "Server" {
		Out.push("RouteServer");
	}

	if Preset.Shell == "Tauri" && Preset.Workbench != "None" {
		Out.push("RouteWindow");
	}

	if Preset.Workbench == "Embedded" {
		Out.push("RouteEmbedded");
	}

	if matches!(Preset.Transport.as_str(), "TauriChannel" | "TauriIPC")
		&& Preset.Workbench != "Sky"
	{
		Out.push("RouteIPC");
	}

	if matches!(Preset.ExtensionHost.as_str(), "CocoonNode" | "CocoonInProcess")
		|| matches!(Preset.Transport.as_str(), "VineGRPC" | "VineGRPCWeb")
	{
		Out.push("RouteCocoon");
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
