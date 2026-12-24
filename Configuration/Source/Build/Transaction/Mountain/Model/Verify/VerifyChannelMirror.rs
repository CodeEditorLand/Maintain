//! # Build::Transaction::Mountain::Model::Verify::VerifyChannelMirror: Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's

/// Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's
/// `Route` table (`Alias`, `Predicate`, `Tier`).
///
/// # Errors
///
/// Returns an error naming the mirror when its bytes differ from what
/// `Codegen::Sync::Registry::Route` renders.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch("../Common/Configuration/Source/Workbench/IPC/Channel.rs");

	Directives.Watch("../Wind/Source/IPC/ChannelRouteMap.ts");

	let LandRoot = crate::Runtime::Root::Fn::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Artefact = crate::Codegen::Sync::Registry::Route::Fn::Fn(&LandRoot)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Drifted = crate::Codegen::Engine::Emit::Write::Fn(
		&Artefact.Path,
		&Artefact.Text,
		"Maintain Codegen Sync",
		true,
		None,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })?
	.Changed;

	if Drifted {
		return Err(format!(
			"{}: drifted from Common's Route table; run `Maintain Codegen Sync`",
			Artefact.Path.display()
		)
		.into());
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as VerifyChannelMirror;
use crate::Build::Transaction::Mountain::Model::Header::EditorModel_Header_Text::Const as EditorModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Header::TrackModel_Header_Text::Const as TrackModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Emit::EmitEditorModel::Fn as EmitEditorModel;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyProtocolAuthority::Fn as VerifyProtocolAuthority;
use crate::Build::Transaction::Mountain::Model::Emit::EmitTrackModel::Fn as EmitTrackModel;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Render::Fn as Track_Model_Render;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Text::Fn as Track_Model_Text;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyClaims::Fn as VerifyClaims;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
