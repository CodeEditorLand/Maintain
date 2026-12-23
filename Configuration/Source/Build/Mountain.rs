//! # Build::Mountain: Mountain's build composition, owned by Maintain
//!
//! ## Contract
//!
//! - `Fn(Root:&Path, IsDev:bool) -> Result<(), String>`: run Mountain's ordered
//!   build pipeline from `Root`, emit generated tables into
//!   `Root/Configuration/Generated/Rest`
//!   (`Common::Surface::Path::RestGeneratedRoot`), and return the outcome.
//! - `Generated() -> PathBuf`: `Configuration/Generated/Rest` under the
//!   Mountain root.
//! - `Out(<File>, <Text>)`: write one generated file through `Eliminate::Emit`
//!   (provenance + write-if-changed).
//! - `Require_Fact(<At>, <What>, <File>) -> Result<(), String>`: refuse a
//!   missing required fact file, naming it and the generated file it would
//!   derive (shared by every Rest-fact emitter).
//! - `MUST` restore the process working directory after running (mechanism:
//!   saved cwd + restore on every exit path).
//!
//! ## Limits
//!
//! - Does not call `tauri_build::build()`; the Mountain build script keeps that
//!   call (Tauri's own build hook) after this composition returns.
//! - Does not resolve the environment or write Tauri config; the child modules
//!   own those.

use std::path::{Path, PathBuf};

use Compositional::Build::Build;

mod Cfg;

mod Agent;

mod Constants;

mod Lifecycle;

pub mod EffectClaims;

mod Environment;

pub mod Model;

mod Registry;

mod Tauri;

mod TauriConfig;

use Cfg::EmitCfgFlags;
use Agent::EmitAgentDirectories;
use Constants::EmitConstants;
use TauriConfig::EmitTauriConfig;
use Lifecycle::EmitLifecycle;
use EffectClaims::EmitEffectClaims;
use Environment::PrewarmEnvironment;
use Model::{
	EmitEditorModel,
	EmitTrackModel,
	VerifyChannelMirror,
	VerifyClaims,
	VerifyProtocolAuthority,
};
use Registry::{
	EmitRouteRegistration,
	SettleExpandedRegistries,
	SettleRegistries,
};
use Tauri::{Configure_Tauri, Ensure_Extensions_Manifest};

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// its `frontendDist`. The Tauri CLI validates the asset directory before
/// Cargo runs Mountain's build script, so the build driver prepares the
/// private frontend after Sky has built `Sky/Target`.
pub(super) fn Prepare_Frontend(Root:&Path) -> Result<(), String> {
	Tauri::Prepare_Frontend(Root).map_err(|Cause| Cause.to_string())
}

/// The Rest-derived directory the generated tables are written to.
pub(super) const SourceGeneratedRoot:&str =
	Common::Surface::Path::RestGeneratedRoot;

/// Emit the `Route*` cfg features the resolved preset needs.
///
/// The five route gates (`RouteServer`, `RouteWindow`, `RouteEmbedded`,
/// `RouteIPC`, `RouteCocoon`) are declared in Mountain's `Cargo.toml` but not
/// in `default`; the build script emits the ones the preset's route
/// dimensions require, so a `Server` build does not compile the Cocoon/Vine
/// or IPC branches. With no `LandPreset` (a plain `cargo build`/`cargo test`)
/// all five are emitted, keeping the reference build whole.
/// `VineGRPC`/`VineGRPCWeb` routes also emit `RouteCocoon` even when the
/// extension host is `None`/`GroveWASM`/`WebWorker`: the renderer's gRPC client
/// still needs the Vine server compiled.
fn Emit_Route_Features(
	Directives:&mut Build,

	Environment:&bbtree::unsync::BBTreeMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
	let Preset_Name =
		Environment.get("LandPreset").cloned().unwrap_or_default();

	Directives.Watch_Env("LandPreset");

	if Preset_Name.is_empty() {
		for Feature in [
			"RouteServer",
			"RouteWindow",
			"RouteEmbedded",
			"RouteIPC",
			"RouteCocoon",
		] {
			Directives.Cfg_Value("feature", Feature);
		}

		return Ok(());
	}

	let LandRoot = crate::Runtime::Root::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Preset = crate::Build::Route::Preset_Row(&LandRoot, &Preset_Name)
		.map_err(|Each| -> Box<dyn std::error::Error> {
			Each.to_string().into()
		})?
		.ok_or_else(|| -> Box<dyn std::error::Error> {
			format!("no route preset `{Preset_Name}` for route features").into()
		})?;

	if Preset.Workbench == "Server" {
		Directives.Cfg_Value("feature", "RouteServer");
	}

	if Preset.Shell == "Tauri" && Preset.Workbench != "None" {
		Directives.Cfg_Value("feature", "RouteWindow");
	}

	if Preset.Workbench == "Embedded" {
		Directives.Cfg_Value("feature", "RouteEmbedded");
	}

	if matches!(Preset.Transport.as_str(), "TauriChannel" | "TauriIPC")
		&& Preset.Workbench != "Sky"
	{
		Directives.Cfg_Value("feature", "RouteIPC");
	}

	if matches!(Preset.ExtensionHost.as_str(), "CocoonNode" | "CocoonInProcess")
		|| matches!(Preset.Transport.as_str(), "VineGRPC" | "VineGRPCWeb")
	{
		Directives.Cfg_Value("feature", "RouteCocoon");
	}

	Ok(())
}

/// The Rest-derived directory the generated tables are written to.
pub(super) fn Generated() -> PathBuf { PathBuf::from(SourceGeneratedRoot) }

/// Write one generated file into `Generated()` through the shared Emit stage.
///
/// # Errors
///
/// Returns an error when the file cannot be written.
pub(super) fn Out(
	File:&str,

	Text:&str,
) -> Result<(), Box<dyn std::error::Error>> {
	Eliminate::Emit::Write(&Generated().join(File), Text, "Mountain Build")
		.map(|_| ())
		.map_err(|Each| -> Box<dyn std::error::Error> {
			Each.to_string().into()
		})
}

/// Refuse a missing required fact instead of reusing a stale generated file.
///
/// # Errors
///
/// Returns a message naming the absent fact and the generated file it would
/// derive when `At` is not a file.
pub(super) fn Require_Fact(
	At:&Path,

	What:&str,

	File:&str,
) -> Result<(), String> {
	match At.is_file() {
		true => Ok(()),

		false => {
			Err(format!(
				"{What} facts absent ({}); cannot derive {File}",
				At.display()
			))
		},
	}
}

/// Run Mountain's ordered build pipeline from `Root`.
///
/// # Errors
///
/// Returns the failing stage's message when any emitter, directive emission or
/// manifest check fails.
pub fn Fn(Root:&Path, IsDev:bool) -> Result<(), String> {
	let Original = std::env::current_dir().map_err(|Each| Each.to_string())?;

	let Absolute = match Root.is_absolute() {
		true => Root.to_path_buf(),

		false => Original.join(Root),
	};

	std::env::set_current_dir(&Absolute).map_err(|Each| {
		format!("cannot enter {}: {Each}", Absolute.display())
	})?;

	let Outcome = Run(IsDev);

	let _ = std::env::set_current_dir(&Original);

	Outcome.map_err(|Each| Each.to_string())
}

/// The pipeline body, run from the Mountain root.
fn Run(IsDev:bool) -> Result<(), Box<dyn std::error::Error>> {
	if std::env::var("CARGO_FEATURE_WATER_GENERATED").is_ok() {
		println!(
			"cargo:rerun-if-changed={}",
			std::env::current_dir()?
				.join("Configuration")
				.join("Generated")
				.join("Water")
				.display()
		);
	}

	let mut Directives = Build::New();

	Identity::Emit::Fn(&mut Directives, &std::env::current_dir()?)?;

	let (Environment, Discovered) =
		Compositional::Environment::Resolve(&mut Directives)?;

	PrewarmEnvironment(&mut Directives, &Environment, &Discovered)?;

	EmitEditorModel(&mut Directives)?;

	EmitTrackModel(&mut Directives)?;

	EmitCfgFlags(&mut Directives)?;

	EmitAgentDirectories(&mut Directives)?;

	EmitConstants(&mut Directives)?;

	EmitTauriConfig(&mut Directives)?;

	EmitLifecycle(&mut Directives)?;

	EmitEffectClaims(&mut Directives)?;

	SettleExpandedRegistries(&mut Directives)?;

	EmitRouteRegistration(&mut Directives)?;

	SettleRegistries(&mut Directives)?;

	VerifyProtocolAuthority(&mut Directives)?;

	VerifyChannelMirror(&mut Directives)?;

	VerifyClaims()?;

	Configure_Tauri(&mut Directives, &Environment, IsDev)?;

	Directives.Watch("Proto/Vine.proto");

	Compositional::Environment::Emit_Tiers(
		&mut Directives,
		&Environment,
		&Compositional::Environment::Declared_Features(std::path::Path::new(
			"Cargo.toml",
		)),
	);

	Emit_Route_Features(&mut Directives, &Environment)?;

	// Dev logging is a debug-profile capability: a product/release build has
	// no `dev_log!` body compiled in at all (feature-gated, not runtime-gated).
	Directives.Watch_Env("PROFILE");

	if std::env::var("PROFILE").as_deref() == Ok("debug") {
		Directives.Cfg_Value("feature", "DevLog");
	}

	Compositional::Environment::Emit_Profile(&mut Directives, &Environment);

	Compositional::Environment::Emit_Telemetry(&mut Directives, &Environment);

	Directives.Emit()?;

	Ensure_Extensions_Manifest();

	Ok(())
}
