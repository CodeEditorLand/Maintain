//! # Build::Transaction::Mountain::Pipeline::Run: The pipeline body, run from the Mountain root.

/// The pipeline body, run from the Mountain root.
pub(crate) fn Fn(IsDev:bool) -> Result<(), Box<dyn std::error::Error>> {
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
		Compositional::Environment::Resolve::Resolve::Fn(&mut Directives)?;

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

	Compositional::Environment::Emit::Emit_Tiers::Fn(
		&mut Directives,
		&Environment,
		&Compositional::Environment::Manifest::Declared_Features::Fn(
			std::path::Path::new("Cargo.toml"),
		),
	);

	Emit_Route_Features(&mut Directives, &Environment)?;

	// Dev logging is a debug-profile capability: a product/release build has
	// no `dev_log!` body compiled in at all (feature-gated, not runtime-gated).
	Directives.Watch_Env("PROFILE");

	if !crate::Build::Resolution::Route::Output::Features::DevLog_Active()
		&& std::env::var("PROFILE").as_deref() == Ok("debug")
	{
		Directives.Cfg_Value("feature", "DevLog");
	}

	Compositional::Environment::Emit::Emit_Profile::Fn(
		&mut Directives,
		&Environment,
	);

	Compositional::Environment::Emit::Emit_Telemetry::Fn(
		&mut Directives,
		&Environment,
	);

	Directives.Emit()?;

	Ensure_Extensions_Manifest();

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
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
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
