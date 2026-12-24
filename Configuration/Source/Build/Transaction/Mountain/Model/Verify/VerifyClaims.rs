//! # Build::Transaction::Mountain::Model::Verify::VerifyClaims: Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.

// ===========================================================================
// Claims: Mountain waits for Sky/Pages. The build polls the store when it is
// present and refuses naming the missing artefact, so a Mountain build cannot
// silently run on a tree Sky has not published yet.
// ===========================================================================
/// Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.
///
/// # Errors
///
/// Returns an error naming the waiting artefacts when a claim is not ready;
/// an absent store skips the check.
pub(crate) fn Fn() -> Result<(), Box<dyn std::error::Error>> {
	if !crate::Build::Contract::Fact::Legacy::Fn() {
		println!("cargo:warning=store legacy disabled; claim check skipped");

		return Ok(());
	}

	Constructive::Emit::Verify::Verify_Claims::Fn(std::path::Path::new(
		"../../Target/Knowledge.redb",
	))
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as VerifyClaims;
use crate::Build::Transaction::Mountain::Model::Header::EditorModel_Header_Text::Const as EditorModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Header::TrackModel_Header_Text::Const as TrackModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Emit::EmitEditorModel::Fn as EmitEditorModel;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyProtocolAuthority::Fn as VerifyProtocolAuthority;
use crate::Build::Transaction::Mountain::Model::Emit::EmitTrackModel::Fn as EmitTrackModel;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Render::Fn as Track_Model_Render;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Text::Fn as Track_Model_Text;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyChannelMirror::Fn as VerifyChannelMirror;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
