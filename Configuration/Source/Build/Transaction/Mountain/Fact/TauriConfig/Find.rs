//! # Build::Transaction::Mountain::Fact::TauriConfig::Find: Find one selected key in the parsed fact rows.

/// Find one selected key in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed:&'a [Common::TauriConfig::Row::Row],

	Key:&str,

	At:&Path,
) -> Result<&'a Common::TauriConfig::Row::Row, String> {
	Parsed.iter().find(|Each| Each.Key == Key).ok_or_else(|| {
		format!("{}: {Key} is not in the Tauri config fact", At.display())
	})
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Find;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
