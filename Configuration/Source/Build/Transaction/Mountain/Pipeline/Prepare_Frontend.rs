//! # Build::Transaction::Mountain::Pipeline::Prepare_Frontend: Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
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

/// Materialize `Element/Mountain/Target/frontend` before the Tauri CLI checks
/// its `frontendDist`. The Tauri CLI validates the asset directory before
/// Cargo runs Mountain's build script, so the build driver prepares the
/// private frontend after Sky has built `Sky/Target`.
pub(crate) fn Fn(Root:&Path) -> Result<(), String> {
	crate::Build::Transaction::Mountain::Tauri::Prepare_Frontend::Fn(Root)
		.map_err(|Cause| Cause.to_string())
}
