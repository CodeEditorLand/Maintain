//! # Build::Transaction::Mountain::Model::Emit::EmitTrackModel: Derives the track registration table from the source tree and writes

/// Derives the track registration table from the source tree and writes
/// `Generated/Rest/TrackModel.rs`.
///
/// # Errors
///
/// Returns an error when `CARGO_MANIFEST_DIR` is unset, the derivation fails,
/// or the output cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest.rs");

	Directives
		.Watch("Configuration/Source/Track/Effect/CreateEffectForRequest");

	let RootDirectory = std::env::var("CARGO_MANIFEST_DIR")?;

	let Model = Lower::Track::Pipeline::Emit::Fn::Fn(std::path::Path::new(&RootDirectory))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Every file the derivation read is a rebuild input. A derivation that
	// reads a file it does not declare is a stale model waiting for a rebuild
	// that never comes.
	for Each in &Model.Input {
		Directives.Watch(Each);
	}

	// Rewrite only when the bytes change: touching the file forces every
	// consumer to rebuild for a model that is identical.
	Out("TrackModel.rs", &Track_Model_Render(&Model))?;

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as EmitTrackModel;
use crate::Build::Transaction::Mountain::Model::Header::EditorModel_Header_Text::Const as EditorModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Header::TrackModel_Header_Text::Const as TrackModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Emit::EmitEditorModel::Fn as EmitEditorModel;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyProtocolAuthority::Fn as VerifyProtocolAuthority;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Render::Fn as Track_Model_Render;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Text::Fn as Track_Model_Text;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyClaims::Fn as VerifyClaims;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyChannelMirror::Fn as VerifyChannelMirror;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
