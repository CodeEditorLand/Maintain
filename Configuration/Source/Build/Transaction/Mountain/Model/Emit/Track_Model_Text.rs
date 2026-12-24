//! # Build::Transaction::Mountain::Model::Emit::Track_Model_Text: Render the generated `TrackModel.rs` text from one Mountain root.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Track_Model_Text;
use crate::Build::Transaction::Mountain::Model::Header::EditorModel_Header_Text::Const as EditorModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Header::TrackModel_Header_Text::Const as TrackModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Emit::EmitEditorModel::Fn as EmitEditorModel;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyProtocolAuthority::Fn as VerifyProtocolAuthority;
use crate::Build::Transaction::Mountain::Model::Emit::EmitTrackModel::Fn as EmitTrackModel;
use crate::Build::Transaction::Mountain::Model::Emit::Track_Model_Render::Fn as Track_Model_Render;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyClaims::Fn as VerifyClaims;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyChannelMirror::Fn as VerifyChannelMirror;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;

/// Render the generated `TrackModel.rs` text from one Mountain root.
///
/// # Errors
///
/// Returns the derivation message when `Lower::Track::Pipeline::Emit::Fn::Fn` refuses the
/// source tree.
pub(crate) fn Fn(Root:&Path) -> Result<String, String> {
	let Model = Lower::Track::Pipeline::Emit::Fn::Fn(Root)?;

	Ok(Track_Model_Render(&Model))
}
