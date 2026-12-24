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
		&Compositional::Environment::Manifest::Declared_Features::Fn(std::path::Path::new(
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

	Compositional::Environment::Emit::Emit_Profile::Fn(&mut Directives, &Environment);

	Compositional::Environment::Emit::Emit_Telemetry::Fn(&mut Directives, &Environment);

	Directives.Emit()?;

	Ensure_Extensions_Manifest();

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Config::Cfg::Fn as EmitCfgFlags;
use crate::Build::Transaction::Mountain::Fact::Agent::EmitAgentDirectories::Fn as EmitAgentDirectories;
use crate::Build::Transaction::Mountain::Fact::Constants::EmitConstants::Fn as EmitConstants;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::EmitLifecycle::Fn as EmitLifecycle;
use crate::Build::Transaction::Mountain::Fact::EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims;
use crate::Build::Transaction::Mountain::Config::Environment::Fn as PrewarmEnvironment;
use crate::Build::Transaction::Mountain::Model::Emit::EmitEditorModel::Fn as EmitEditorModel;
use crate::Build::Transaction::Mountain::Model::Emit::EmitTrackModel::Fn as EmitTrackModel;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyChannelMirror::Fn as VerifyChannelMirror;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyClaims::Fn as VerifyClaims;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyProtocolAuthority::Fn as VerifyProtocolAuthority;
use crate::Build::Transaction::Mountain::Registry::EmitRouteRegistration::Fn as EmitRouteRegistration;
use crate::Build::Transaction::Mountain::Registry::SettleExpandedRegistries::Fn as SettleExpandedRegistries;
use crate::Build::Transaction::Mountain::Registry::SettleRegistries::Fn as SettleRegistries;
use crate::Build::Transaction::Mountain::Tauri::Configure_Tauri::Fn as Configure_Tauri;
use crate::Build::Transaction::Mountain::Tauri::Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest;
use crate::Build::Transaction::Mountain::Tauri;
