//! # Build::Resolution::Route::Output::Features: the unified feature core and the route branches a preset activates at runtime

/// The unified feature core every generated profile compiles in both plans
/// (non-Reactor and Reactor). Mountain's `FeatureCore` feature implies all
/// five `Route*` capabilities; flavor differences are resolved at runtime from
/// the generated profile/flavor/shell/transport adapters, never by omitting a
/// core capability from a flavor.
pub const Core_Feature:&str = "FeatureCore";

/// The five route capabilities the unified core always compiles, in canonical
/// order.
pub const Core_Route_Gates:[&str; 5] =
	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"];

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

/// The Air-side Reactor compile gate selected by a desktop `-reactor` profile.
/// It is declared by `Element/Air/Cargo.toml`, not by Mountain or Rest, and
/// travels to the Air sidecar build through the resolved `AirFeatures` key.
pub const Air_Reactor_Gate:&str = "ReactorIndexing";

/// Whether a preset shell builds the Rest server tree (`Browser` or `Node`)
/// rather than the Tauri/Electron desktop path. This is the single shell
/// classification every generator, gate and build branch reads.
pub fn Is_Rest_Shell(Shell:&str) -> bool { matches!(Shell, "Browser" | "Node") }

/// The route branches a route preset activates at runtime.
///
/// `None` or an empty preset is the reference build and activates all five
/// route branches. This list is the generated flavor/shell/transport adapter
/// metadata (`Profile_Descriptor::Route_Features`): every flavor compiles the
/// unified `Core_Feature` core, and the runtime `Route::Branch::Predicate`
/// adapters execute only the branches listed here for the active route.
/// `DebugREPL` and `DevLog` are selected separately by the route profile name
/// so a debug profile can enable them without a build-script profile-name
/// guess. Every debug profile is runtime-probed, so every debug profile is
/// driven through the Rust DebugREPL control plane.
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

/// Whether a route profile name selects the `DebugREPL` Cargo feature.
///
/// Every debug profile is runtime-probed: the packaged debug binary (the
/// Reactor variation included) is driven through the Rust DebugREPL control
/// plane, so a debug build that omits this gate cannot be exercised by the
/// REPL probes. Production, release and bundler-preparation profiles never
/// select it. `DebugREPL` implies `ResearchPreview` in Mountain's manifest.
pub fn Debug_REPL(Profile:&str) -> bool {
	crate::Configuration::Profile::Kind::Is_Debug(Profile)
}

/// Whether a real route Cargo feature is active for the running build script.
pub fn Active() -> bool {
	if Hosted::Environment::Read::String("CARGO_FEATURE_FEATURECORE").is_some()
	{
		return true;
	}

	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"]
		.iter()
		.any(|Feature| {
			Hosted::Environment::Read::String(&format!(
				"CARGO_FEATURE_{}",
				Feature.to_uppercase()
			))
			.is_some()
		})
}

/// Whether the real `DevLog` Cargo feature is active for the running build
/// script.
pub fn DevLog_Active() -> bool {
	Hosted::Environment::Read::String("CARGO_FEATURE_DEVLOG").is_some()
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};

use crate::Build::Resolution::Route::Preset::Preset_Row::Fn as Preset_Row;
