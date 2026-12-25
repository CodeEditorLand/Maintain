//! # Build::Transaction::Mountain::Pipeline::Emit_Route_Features: Emit the `Route*` cfg features the resolved preset needs.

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
pub(crate) fn Fn(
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

	let LandRoot = crate::Runtime::Root::Fn::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Preset = crate::Build::Resolution::Route::Preset::Preset_Row::Fn(
		&LandRoot,
		&Preset_Name,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })?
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

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::{
	Config::{Cfg::Fn as EmitCfgFlags, Environment::Fn as PrewarmEnvironment},
	Fact::{
		Agent::EmitAgentDirectories::Fn as EmitAgentDirectories,
		Constants::EmitConstants::Fn as EmitConstants,
		EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims,
		Lifecycle::EmitLifecycle::Fn as EmitLifecycle,
		TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig,
	},
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
		},
		Verify::{
			VerifyChannelMirror::Fn as VerifyChannelMirror,
			VerifyClaims::Fn as VerifyClaims,
			VerifyProtocolAuthority::Fn as VerifyProtocolAuthority,
		},
	},
	Pipeline::{
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Registry::{
		EmitRouteRegistration::Fn as EmitRouteRegistration,
		SettleExpandedRegistries::Fn as SettleExpandedRegistries,
		SettleRegistries::Fn as SettleRegistries,
	},
	Tauri,
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
	},
};
