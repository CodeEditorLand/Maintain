//! # Build::Transaction::Mountain::Model::Emit::EmitEditorModel: Reads the `Editor` plan from `Knowledge.redb`, lowers it and writes

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as EmitEditorModel;
use crate::Build::Transaction::Mountain::Model::Header::EditorModel_Header_Text::Const as EditorModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Header::TrackModel_Header_Text::Const as TrackModel_Header_Text;
use crate::Build::Transaction::Mountain::Model::Verify::VerifyProtocolAuthority::Fn as VerifyProtocolAuthority;
use crate::Build::Transaction::Mountain::Model::Emit::EmitTrackModel::Fn as EmitTrackModel;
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

// ===========================================================================
// Editor model: the `Editor` plan is a record in `Knowledge.redb` (no JSON
// file). This script validates it and emits the macro invocation into
// `Generated/Rest/`, so `Source/Editor/Model.rs` is ordinary generated Rust and
// the consumer never reads the plan by itself.
//
// The schema check happens here rather than in the macro so a stale plan
// fails with the file name and the version it declared, which is the
// message a reader needs. The macro re-checks the version because it must
// also be safe when a caller feeds it a literal directly.
// ===========================================================================
/// Reads the `Editor` plan from `Knowledge.redb`, lowers it and writes
/// `Generated/Rest/EditorModel.rs`.
///
/// # Errors
///
/// Returns an error when `Lower::Lowering::Entry::Plan::Fn` rejects the plan or the output cannot
/// be written; an absent legacy store or `Editor` plan reuses the committed
/// module with a note.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	if !crate::Build::Contract::Fact::Legacy::Fn() {
		println!(
			"cargo:warning=store legacy disabled; reusing existing EditorModel.rs"
		);

		return Ok(());
	}

	let Plans = match Store::Build::Plan::Read(Knowledge) {
		Ok(Plans) => Plans,

		Err(Error) => {
			println!(
				"cargo:warning=Store plan `Editor` unavailable from Knowledge.redb ({Error}); reusing existing EditorModel.rs"
			);

			return Ok(());
		},
	};

	let Some(Plan) = Plans.iter().find(|Each| Each.ID == "Editor") else {
		println!(
			"cargo:warning=Store plan `Editor` was absent from Knowledge.redb; reusing existing EditorModel.rs"
		);

		return Ok(());
	};

	// The schema check and the expansion are one call, because both are
	// decisions about the plan rather than about building. They live in the
	// consumer library where a test exercises them; this script knows only
	// where the plan is and where the output goes.
	let Model = Lower::Lowering::Entry::Plan::Fn(&Plan.Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Header = Store::Build::Emit::Header_Asset::Fn(EditorModel_Header_Text);

	Out("EditorModel.rs", &format!("{Header}{Model}\n"))?;

	Ok(())
}
